use crate::cli::ProductSection;
use crate::model::{ProductDetail, SearchResult};

fn format_cache_line(cached_at: Option<u64>) -> String {
    match cached_at {
        Some(ts) => {
            let dt = chrono::DateTime::from_timestamp(ts as i64, 0);
            match dt {
                Some(dt) => format!("*Data from: {} UTC*\n\n", dt.format("%Y-%m-%d %H:%M:%S")),
                None => String::new(),
            }
        }
        None => String::new(),
    }
}

fn format_price(price: f64) -> String {
    // Format with German-style comma decimal for consistency with amazon.de
    format!("€{:.2}", price)
}

pub fn format_search_results(result: &SearchResult, cached_at: Option<u64>) -> String {
    let mut out = String::new();

    out.push_str(&format_cache_line(cached_at));

    let total_str = result
        .total_results
        .map(|t| format!(" of {t}"))
        .unwrap_or_default();

    out.push_str(&format!(
        "## Amazon.de: \"{}\" (showing {}{})\n\n",
        result.query,
        result.products.len(),
        total_str
    ));

    if result.products.is_empty() {
        out.push_str("No results found.\n");
        return out;
    }

    for (i, product) in result.products.iter().enumerate() {
        out.push_str(&format!("### {}. {}\n", i + 1, product.name));

        match (product.price, product.original_price) {
            (Some(price), Some(orig)) if orig > price => {
                let discount = ((1.0 - price / orig) * 100.0).round() as u32;
                out.push_str(&format!(
                    "- **Price:** {} ~~{}~~ (-{discount}%)\n",
                    format_price(price),
                    format_price(orig)
                ));
            }
            (Some(price), _) => {
                out.push_str(&format!("- **Price:** {}\n", format_price(price)));
            }
            _ => {}
        }

        if let Some(rating) = product.rating {
            let count_str = product
                .review_count
                .map(|c| format!(" ({c} reviews)"))
                .unwrap_or_default();
            out.push_str(&format!("- **Rating:** {rating:.1}/5{count_str}\n"));
        }

        if product.is_prime {
            out.push_str("- **Prime:** Yes\n");
        }

        out.push_str(&format!("- **ASIN:** {}\n", product.asin));
        out.push_str(&format!("- **URL:** {}\n", product.url));
        out.push('\n');

        if i < result.products.len() - 1 {
            out.push_str("---\n\n");
        }
    }

    out
}

pub fn format_product_detail(
    product: &ProductDetail,
    section: Option<ProductSection>,
    cached_at: Option<u64>,
) -> String {
    let mut out = String::new();

    out.push_str(&format_cache_line(cached_at));

    match section {
        Some(ProductSection::Overview) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_overview(product));
        }
        Some(ProductSection::Description) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_description(product));
        }
        Some(ProductSection::Features) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_features(product));
        }
        Some(ProductSection::Specifications) => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_specifications(product));
        }
        None => {
            out.push_str(&format!("# {}\n\n", product.name));
            out.push_str(&format_overview(product));
            out.push_str(&format_description(product));
            out.push_str(&format_features(product));
            out.push_str(&format_specifications(product));
        }
    }

    out
}

fn format_overview(product: &ProductDetail) -> String {
    let mut out = String::new();
    out.push_str("## Overview\n\n");

    if let Some(ref brand) = product.brand {
        out.push_str(&format!("- **Brand:** {brand}\n"));
    }

    match (product.price, product.original_price) {
        (Some(price), Some(orig)) if orig > price => {
            let discount = ((1.0 - price / orig) * 100.0).round() as u32;
            out.push_str(&format!(
                "- **Price:** {} ~~{}~~ (-{discount}%)\n",
                format_price(price),
                format_price(orig)
            ));
        }
        (Some(price), _) => {
            out.push_str(&format!("- **Price:** {}\n", format_price(price)));
        }
        _ => {}
    }

    if let Some(rating) = product.rating {
        let count_str = product
            .review_count
            .map(|c| format!(" ({c} reviews)"))
            .unwrap_or_default();
        out.push_str(&format!("- **Rating:** {rating:.1}/5{count_str}\n"));
    }

    if product.is_prime {
        out.push_str("- **Prime:** Yes\n");
    }

    if let Some(ref avail) = product.availability {
        out.push_str(&format!("- **Availability:** {avail}\n"));
    }

    if !product.categories.is_empty() {
        out.push_str(&format!(
            "- **Category:** {}\n",
            product.categories.join(" > ")
        ));
    }

    out.push_str(&format!("- **ASIN:** {}\n", product.asin));
    out.push_str(&format!("- **URL:** {}\n", product.url));
    out.push('\n');

    out
}

fn format_description(product: &ProductDetail) -> String {
    let mut out = String::new();

    if let Some(ref desc) = product.description {
        out.push_str("## Description\n\n");
        out.push_str(desc);
        out.push_str("\n\n");
    }

    out
}

fn format_features(product: &ProductDetail) -> String {
    let mut out = String::new();

    if !product.features.is_empty() {
        out.push_str("## Features\n\n");
        for feature in &product.features {
            out.push_str(&format!("- {feature}\n"));
        }
        out.push('\n');
    }

    out
}

fn format_specifications(product: &ProductDetail) -> String {
    let mut out = String::new();

    if !product.specifications.is_empty() {
        out.push_str("## Specifications\n\n");
        out.push_str("| Property | Value |\n");
        out.push_str("|----------|-------|\n");
        for (key, value) in &product.specifications {
            out.push_str(&format!("| {key} | {value} |\n"));
        }
        out.push('\n');
    }

    out
}
