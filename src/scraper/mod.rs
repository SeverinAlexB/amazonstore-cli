pub mod helpers;
pub mod product;
pub mod search;

use crate::error::AppError;
use fs2::FileExt;
use rquest::Client;
use rquest_util::Emulation;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::time::sleep;
use tracing::debug;

const MIN_REQUEST_INTERVAL_MS: u128 = 1000;

pub struct AmazonClient {
    client: Client,
    cache_dir: PathBuf,
}

impl AmazonClient {
    pub fn new(cache_dir: &PathBuf) -> Result<Self, AppError> {
        let client = Client::builder()
            .emulation(Emulation::Firefox136)
            .timeout(Duration::from_secs(30))
            .build()?;

        fs::create_dir_all(cache_dir)
            .map_err(|e| AppError::Cache(format!("Failed to create cache directory: {e}")))?;

        Ok(Self {
            client,
            cache_dir: cache_dir.clone(),
        })
    }

    fn acquire_lock(&self) -> Result<fs::File, AppError> {
        let lock_path = self.cache_dir.join("rate_limit.lock");
        let lock_file = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)
            .map_err(|e| AppError::Cache(format!("Failed to open lock file: {e}")))?;

        lock_file
            .lock_exclusive()
            .map_err(|e| AppError::Cache(format!("Failed to acquire lock: {e}")))?;

        Ok(lock_file)
    }

    async fn rate_limit(&self) -> Result<(), AppError> {
        let lock_file = self.acquire_lock()?;
        let window_path = self.cache_dir.join("rate_limit_window.json");

        let mut timestamps: Vec<u128> = if window_path.exists() {
            let content = fs::read_to_string(&window_path).unwrap_or_default();
            serde_json::from_str(&content).unwrap_or_default()
        } else {
            Vec::new()
        };

        let now_millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AppError::Cache(format!("Time error: {e}")))?
            .as_millis();

        let window_millis: u128 = 60_000;
        timestamps.retain(|&ts| now_millis.saturating_sub(ts) < window_millis);

        if let Some(&last) = timestamps.last() {
            let elapsed = now_millis.saturating_sub(last);
            if elapsed < MIN_REQUEST_INTERVAL_MS {
                let wait = MIN_REQUEST_INTERVAL_MS - elapsed;
                debug!("Rate limiter: waiting {wait}ms");
                lock_file.unlock().ok();
                sleep(Duration::from_millis(wait as u64)).await;

                let lock_file = self.acquire_lock()?;
                let now_millis = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|e| AppError::Cache(format!("Time error: {e}")))?
                    .as_millis();

                timestamps = if window_path.exists() {
                    let content = fs::read_to_string(&window_path).unwrap_or_default();
                    serde_json::from_str(&content).unwrap_or_default()
                } else {
                    Vec::new()
                };
                timestamps.retain(|&ts| now_millis.saturating_sub(ts) < window_millis);
                timestamps.push(now_millis);

                let json = serde_json::to_string(&timestamps)
                    .map_err(|e| AppError::Cache(format!("Serialization error: {e}")))?;
                fs::write(&window_path, json)
                    .map_err(|e| AppError::Cache(format!("Write error: {e}")))?;

                drop(lock_file);
                return Ok(());
            }
        }

        timestamps.push(now_millis);

        let json = serde_json::to_string(&timestamps)
            .map_err(|e| AppError::Cache(format!("Serialization error: {e}")))?;
        fs::write(&window_path, json).map_err(|e| AppError::Cache(format!("Write error: {e}")))?;

        drop(lock_file);
        Ok(())
    }

    fn check_captcha(html: &str) -> bool {
        html.contains("captcha") && html.contains("Type the characters you see in this image")
            || html.contains("/errors/validateCaptcha")
    }

    pub async fn fetch_html(&self, url: &str) -> Result<String, AppError> {
        self.rate_limit().await?;

        let mut retries = 0u32;
        let max_retries = 3;

        loop {
            debug!("GET {url}");

            let response = self
                .client
                .get(url)
                .header(
                    "accept",
                    "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
                )
                .header("accept-language", "de-DE,de;q=0.9,en;q=0.8")
                .header("accept-encoding", "gzip, deflate, br")
                .header("upgrade-insecure-requests", "1")
                .send()
                .await?;

            let status = response.status();

            if status == 429 {
                if retries >= max_retries {
                    return Err(AppError::RateLimited);
                }
                retries += 1;
                let wait = Duration::from_secs(2u64.pow(retries));
                debug!("Rate limited (429), retry {retries}/{max_retries} after {wait:?}");
                sleep(wait).await;
                continue;
            }

            if status == 404 {
                return Err(AppError::NotFound(url.to_string()));
            }

            if status.is_server_error() {
                if retries >= max_retries {
                    return Err(AppError::Api(format!(
                        "Server error {status} after {max_retries} retries"
                    )));
                }
                retries += 1;
                let wait = Duration::from_secs(2u64.pow(retries));
                debug!("Server error ({status}), retry {retries}/{max_retries} after {wait:?}");
                sleep(wait).await;
                continue;
            }

            if !status.is_success() {
                let body = response.text().await.unwrap_or_default();
                return Err(AppError::Api(format!("HTTP {status}: {body}")));
            }

            let html = response.text().await?;

            if Self::check_captcha(&html) {
                return Err(AppError::CaptchaBlocked);
            }

            return Ok(html);
        }
    }
}
