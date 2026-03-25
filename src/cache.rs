use crate::error::AppError;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize, Deserialize)]
struct CacheEntry<T> {
    cached_at: u64,
    data: T,
}

pub struct Cache {
    dir: PathBuf,
}

impl Cache {
    pub fn new(cache_dir: &PathBuf) -> Result<Self, AppError> {
        std::fs::create_dir_all(cache_dir)
            .map_err(|e| AppError::Cache(format!("Failed to create cache directory: {e}")))?;
        Ok(Self {
            dir: cache_dir.clone(),
        })
    }

    fn hash_key(key: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn get<T: DeserializeOwned>(&self, key: &str, ttl: Duration) -> Option<(T, u64)> {
        let hash = Self::hash_key(key);
        let path = self.dir.join(format!("{hash}.json"));
        let content = std::fs::read_to_string(path).ok()?;
        let entry: CacheEntry<T> = serde_json::from_str(&content).ok()?;

        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();

        if now - entry.cached_at > ttl.as_secs() {
            return None;
        }

        Some((entry.data, entry.cached_at))
    }

    pub fn set<T: Serialize>(&self, key: &str, data: &T) -> Result<(), AppError> {
        let hash = Self::hash_key(key);
        let path = self.dir.join(format!("{hash}.json"));

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AppError::Cache(format!("Time error: {e}")))?
            .as_secs();

        let entry = CacheEntry {
            cached_at: now,
            data,
        };

        let json = serde_json::to_string(&entry)
            .map_err(|e| AppError::Cache(format!("Serialization error: {e}")))?;

        std::fs::write(path, json).map_err(|e| AppError::Cache(format!("Write error: {e}")))?;

        Ok(())
    }
}

pub mod ttl {
    use std::time::Duration;

    pub const SEARCH: Duration = Duration::from_secs(60 * 60); // 1 hour
    pub const PRODUCT: Duration = Duration::from_secs(24 * 60 * 60); // 24 hours
}
