mod cache;
mod cli;
mod config;
mod error;
mod model;
mod output;
mod scraper;

use anyhow::Result;
use cache::{Cache, ttl};
use clap::Parser;
use cli::{Cli, Commands};
use config::AppConfig;
use tracing::debug;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let log_level = if cli.debug { "debug" } else { "warn" };
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(log_level)),
        )
        .with_target(false)
        .with_writer(std::io::stderr)
        .init();

    let config = AppConfig::load(cli.no_cache, cli.json);
    debug!("Config loaded: {config:?}");

    let client = scraper::AmazonClient::new(&config.cache_dir)?;
    let cache = Cache::new(&config.cache_dir)?;

    match cli.command {
        Commands::Search { query, limit, sort } => {
            let limit = limit.clamp(1, 100);
            let cache_key = format!("search:{}:{}:{}", query, sort, limit);

            if !config.no_cache
                && let Some((result, cached_at)) =
                    cache.get::<model::SearchResult>(&cache_key, ttl::SEARCH)
            {
                debug!("Cache hit for search");
                if config.json_output {
                    println!("{}", serde_json::to_string_pretty(&result)?);
                } else {
                    print!(
                        "{}",
                        output::format_search_results(&result, Some(cached_at))
                    );
                }
                return Ok(());
            }

            let result = scraper::search::search(&client, &query, limit, sort).await?;

            if let Err(e) = cache.set(&cache_key, &result) {
                debug!("Cache write failed: {e}");
            }

            if config.json_output {
                println!("{}", serde_json::to_string_pretty(&result)?);
            } else {
                print!("{}", output::format_search_results(&result, None));
            }
        }

        Commands::Product { id, section } => {
            let asin = scraper::product::parse_asin(&id)?;
            let cache_key = format!("product:{}", asin);

            if !config.no_cache
                && let Some((product, cached_at)) =
                    cache.get::<model::ProductDetail>(&cache_key, ttl::PRODUCT)
            {
                debug!("Cache hit for product");
                if config.json_output {
                    println!("{}", serde_json::to_string_pretty(&product)?);
                } else {
                    print!(
                        "{}",
                        output::format_product_detail(&product, section, Some(cached_at))
                    );
                }
                return Ok(());
            }

            let product = scraper::product::get_product(&client, &asin).await?;

            if let Err(e) = cache.set(&cache_key, &product) {
                debug!("Cache write failed: {e}");
            }

            if config.json_output {
                println!("{}", serde_json::to_string_pretty(&product)?);
            } else {
                print!("{}", output::format_product_detail(&product, section, None));
            }
        }
    }

    Ok(())
}
