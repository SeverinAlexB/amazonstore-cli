use clap::{Parser, Subcommand, ValueEnum};
use std::fmt;

#[derive(Parser, Debug)]
#[command(
    name = "amazonstore-cli",
    version,
    about = "Search Amazon.de products and prices from the command line"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Bypass local cache
    #[arg(long, global = true)]
    pub no_cache: bool,

    /// Output raw JSON instead of Markdown
    #[arg(long, global = true)]
    pub json: bool,

    /// Verbose debug logging
    #[arg(long, global = true)]
    pub debug: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Search for products on Amazon.de
    Search {
        /// Search query
        query: String,

        /// Maximum number of results (1-100)
        #[arg(long, default_value = "20")]
        limit: u32,

        /// Sort order
        #[arg(long, value_enum, default_value_t = SortOrder::Relevance)]
        sort: SortOrder,
    },

    /// Get detailed product information by ASIN or URL
    Product {
        /// ASIN (e.g. B0CX23V2ZK) or amazon.de URL
        id: String,

        /// Show only a specific section
        #[arg(long, value_enum)]
        section: Option<ProductSection>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortOrder {
    Relevance,
    PriceAsc,
    PriceDesc,
    Rating,
    Newest,
}

impl SortOrder {
    pub fn as_url_param(&self) -> Option<&str> {
        match self {
            SortOrder::Relevance => None,
            SortOrder::PriceAsc => Some("price-asc-rank"),
            SortOrder::PriceDesc => Some("price-desc-rank"),
            SortOrder::Rating => Some("review-rank"),
            SortOrder::Newest => Some("date-desc-rank"),
        }
    }
}

impl fmt::Display for SortOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SortOrder::Relevance => write!(f, "relevance"),
            SortOrder::PriceAsc => write!(f, "price-asc"),
            SortOrder::PriceDesc => write!(f, "price-desc"),
            SortOrder::Rating => write!(f, "rating"),
            SortOrder::Newest => write!(f, "newest"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ProductSection {
    Overview,
    Description,
    Features,
    Specifications,
}

impl fmt::Display for ProductSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProductSection::Overview => write!(f, "overview"),
            ProductSection::Description => write!(f, "description"),
            ProductSection::Features => write!(f, "features"),
            ProductSection::Specifications => write!(f, "specifications"),
        }
    }
}
