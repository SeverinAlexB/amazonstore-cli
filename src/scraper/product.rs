use crate::error::AppError;
use crate::model::ProductDetail;
use crate::scraper::AmazonClient;
use crate::scraper::helpers::{clean_text, parse_price, parse_rating, parse_review_count};
use regex::Regex;
use scraper::{Html, Selector};
use tracing::debug;

/// Parse an ASIN from a plain ASIN string or an Amazon URL.
pub fn parse_asin(input: &str) -> Result<String, AppError> {
    let trimmed = input.trim();

    let asin_re = Regex::new(r"^[A-Z0-9]{10}$").unwrap();
    if asin_re.is_match(trimmed) {
        return Ok(trimmed.to_string());
    }

    let url_re = Regex::new(r"(?:/dp/|/gp/product/)([A-Z0-9]{10})").unwrap();
    if let Some(caps) = url_re.captures(trimmed)
        && let Some(asin) = caps.get(1)
    {
        return Ok(asin.as_str().to_string());
    }

    Err(AppError::InvalidInput(format!(
        "Could not extract ASIN from: {trimmed}. Provide a 10-character ASIN or an amazon.de URL."
    )))
}

pub async fn get_product(client: &AmazonClient, asin: &str) -> Result<ProductDetail, AppError> {
    let url = format!("https://www.amazon.de/dp/{asin}");
    let html = client.fetch_html(&url).await?;
    let document = Html::parse_document(&html);

    let name = extract_title(&document).unwrap_or_default();
    if name.is_empty() {
        if html.contains("Hunde von Amazon") || html.contains("dogs of Amazon") {
            return Err(AppError::NotFound(format!("Product {asin} not found")));
        }
        debug!("Warning: could not extract product title for {asin}");
    }

    let brand = extract_brand(&document);
    let (price, original_price) = extract_prices(&document);
    let rating = extract_rating(&document);
    let review_count = extract_review_count(&document);
    let description = extract_description(&document);
    let features = extract_features(&document);
    let specifications = extract_specifications(&document);
    let categories = extract_categories(&document);
    let availability = extract_availability(&document);
    let image_urls = extract_images(&document, &html);
    let is_prime = check_prime(&document);

    Ok(ProductDetail {
        asin: asin.to_string(),
        name,
        brand,
        price,
        original_price,
        currency: "EUR".to_string(),
        rating,
        review_count,
        url: format!("https://www.amazon.de/dp/{asin}"),
        is_prime,
        description,
        features,
        specifications,
        categories,
        availability,
        image_urls,
    })
}

fn extract_title(document: &Html) -> Option<String> {
    let selectors = [
        "#productTitle",
        "#title span",
        "h1.product-title-word-break",
    ];

    for sel_str in &selectors {
        if let Ok(sel) = Selector::parse(sel_str)
            && let Some(el) = document.select(&sel).next()
        {
            let text = clean_text(&el.text().collect::<String>());
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

fn extract_brand(document: &Html) -> Option<String> {
    let selectors = [
        "a#bylineInfo",
        "#bylineInfo",
        "a.contributorNameID",
        "#brand",
    ];

    for sel_str in &selectors {
        if let Ok(sel) = Selector::parse(sel_str)
            && let Some(el) = document.select(&sel).next()
        {
            let text = clean_text(&el.text().collect::<String>());
            let cleaned = text
                .trim_start_matches("Besuche den ")
                .trim_start_matches("Marke: ")
                .trim_start_matches("Brand: ")
                .trim_end_matches("-Store")
                .trim_end_matches(" Store")
                .trim()
                .to_string();
            if !cleaned.is_empty() {
                return Some(cleaned);
            }
        }
    }
    None
}

fn extract_prices(document: &Html) -> (Option<f64>, Option<f64>) {
    let mut current_price = None;
    let mut original_price = None;

    let price_selectors = [
        "span.priceToPay span.a-offscreen",
        "span.a-price:not([data-a-strike]) span.a-offscreen",
        "#priceblock_ourprice",
        "#priceblock_dealprice",
        "span.apexPriceToPay span.a-offscreen",
        "#corePrice_feature_div span.a-price:not([data-a-strike]) span.a-offscreen",
        "#corePriceDisplay_desktop_feature_div span.a-price:not([data-a-strike]) span.a-offscreen",
    ];

    for sel_str in &price_selectors {
        if current_price.is_some() {
            break;
        }
        if let Ok(sel) = Selector::parse(sel_str)
            && let Some(el) = document.select(&sel).next()
        {
            let text = el.text().collect::<String>();
            current_price = parse_price(&text);
        }
    }

    let orig_selectors = [
        "#corePrice_feature_div span.a-price[data-a-strike] span.a-offscreen",
        "#corePriceDisplay_desktop_feature_div span.a-price[data-a-strike] span.a-offscreen",
        "span.basisPrice span.a-price[data-a-strike] span.a-offscreen",
    ];

    for sel_str in &orig_selectors {
        if original_price.is_some() {
            break;
        }
        if let Ok(sel) = Selector::parse(sel_str)
            && let Some(el) = document.select(&sel).next()
        {
            let text = el.text().collect::<String>();
            let parsed = parse_price(&text);
            // Sanity check: original price should be somewhat close to current price
            if let (Some(orig), Some(curr)) = (parsed, current_price) {
                if orig > curr && orig < curr * 5.0 {
                    original_price = Some(orig);
                }
            } else {
                original_price = parsed;
            }
        }
    }

    (current_price, original_price)
}

fn extract_rating(document: &Html) -> Option<f64> {
    if let Ok(sel) = Selector::parse("#acrPopover")
        && let Some(el) = document.select(&sel).next()
        && let Some(title) = el.value().attr("title")
    {
        return parse_rating(title);
    }

    if let Ok(sel) = Selector::parse("#averageCustomerReviews span.a-icon-alt")
        && let Some(el) = document.select(&sel).next()
    {
        let text = el.text().collect::<String>();
        return parse_rating(&text);
    }

    None
}

fn extract_review_count(document: &Html) -> Option<u32> {
    if let Ok(sel) = Selector::parse("#acrCustomerReviewText")
        && let Some(el) = document.select(&sel).next()
    {
        let text = el.text().collect::<String>();
        return parse_review_count(&text);
    }

    if let Ok(sel) = Selector::parse("#averageCustomerReviews a[href*='customerReviews']")
        && let Some(el) = document.select(&sel).next()
    {
        let text = el.text().collect::<String>();
        return parse_review_count(&text);
    }

    None
}

fn extract_description(document: &Html) -> Option<String> {
    if let Ok(sel) = Selector::parse("#productDescription p, #productDescription span") {
        let texts: Vec<String> = document
            .select(&sel)
            .map(|el| clean_text(&el.text().collect::<String>()))
            .filter(|t| !t.is_empty())
            .collect();

        if !texts.is_empty() {
            return Some(texts.join("\n\n"));
        }
    }

    if let Ok(sel) = Selector::parse("#aplus_feature_div .aplus-v2 p") {
        let texts: Vec<String> = document
            .select(&sel)
            .take(5)
            .map(|el| clean_text(&el.text().collect::<String>()))
            .filter(|t| !t.is_empty())
            .collect();

        if !texts.is_empty() {
            return Some(texts.join("\n\n"));
        }
    }

    None
}

fn extract_features(document: &Html) -> Vec<String> {
    let mut features = Vec::new();

    if let Ok(sel) = Selector::parse("#feature-bullets ul li span.a-list-item") {
        for el in document.select(&sel) {
            let text = clean_text(&el.text().collect::<String>());
            if !text.is_empty()
                && !text.contains("Make sure this fits")
                && !text.contains("Stelle sicher")
            {
                features.push(text);
            }
        }
    }

    features
}

fn extract_specifications(document: &Html) -> Vec<(String, String)> {
    let mut specs = Vec::new();

    let table_selectors = [
        "#productDetails_techSpec_section_1 tr",
        "#productDetails_detailBullets_sections1 tr",
        "table.a-keyvalue tr",
    ];

    let th_sel = Selector::parse("th").unwrap();
    let td_sel = Selector::parse("td").unwrap();

    for sel_str in &table_selectors {
        if !specs.is_empty() {
            break;
        }
        if let Ok(sel) = Selector::parse(sel_str) {
            for row in document.select(&sel) {
                let key = row
                    .select(&th_sel)
                    .next()
                    .map(|el| clean_text(&el.text().collect::<String>()));
                let value = row
                    .select(&td_sel)
                    .next()
                    .map(|el| clean_text(&el.text().collect::<String>()));

                if let (Some(k), Some(v)) = (key, value)
                    && !k.is_empty()
                    && !v.is_empty()
                    && !v.contains("javascript")
                    && !v.contains("window.ue")
                    && !v.contains("P.when(")
                    && v.len() < 500
                {
                    specs.push((k, v));
                }
            }
        }
    }

    if specs.is_empty()
        && let Ok(sel) = Selector::parse("#detailBullets_feature_div li")
    {
        for el in document.select(&sel) {
            let text = el.text().collect::<String>();
            let cleaned = clean_text(&text);
            if let Some(idx) = cleaned.find(" : ") {
                let key = cleaned[..idx].trim().to_string();
                let value = cleaned[idx + 3..].trim().to_string();
                if !key.is_empty()
                    && !value.is_empty()
                    && !value.contains("P.when(")
                    && !value.contains("window.ue")
                    && value.len() < 500
                {
                    specs.push((key, value));
                }
            }
        }
    }

    specs
}

fn extract_categories(document: &Html) -> Vec<String> {
    let mut categories = Vec::new();

    if let Ok(sel) = Selector::parse("#wayfinding-breadcrumbs_container ul li a") {
        for el in document.select(&sel) {
            let text = clean_text(&el.text().collect::<String>());
            if !text.is_empty() {
                categories.push(text);
            }
        }
    }

    categories
}

fn extract_availability(document: &Html) -> Option<String> {
    let selectors = ["#availability span", "#availability", "#outOfStock span"];

    for sel_str in &selectors {
        if let Ok(sel) = Selector::parse(sel_str)
            && let Some(el) = document.select(&sel).next()
        {
            let text = clean_text(&el.text().collect::<String>());
            if !text.is_empty() {
                return Some(text);
            }
        }
    }
    None
}

fn extract_images(document: &Html, html: &str) -> Vec<String> {
    let mut images = Vec::new();

    let re = Regex::new(r#""hiRes"\s*:\s*"(https://[^"]+)""#).unwrap();
    for cap in re.captures_iter(html) {
        if let Some(url) = cap.get(1) {
            let img_url = url.as_str().to_string();
            if !images.contains(&img_url) {
                images.push(img_url);
            }
        }
    }

    if images.is_empty()
        && let Ok(sel) = Selector::parse("#imgTagWrapperId img, #landingImage")
    {
        for el in document.select(&sel) {
            if let Some(src) = el.value().attr("src")
                && src.starts_with("http")
                && !images.contains(&src.to_string())
            {
                images.push(src.to_string());
            }
        }
    }

    images
}

fn check_prime(document: &Html) -> bool {
    Selector::parse("i.a-icon-prime, span.a-icon-prime, #primePopoverContent")
        .ok()
        .is_some_and(|sel| document.select(&sel).next().is_some())
}
