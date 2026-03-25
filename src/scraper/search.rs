use crate::cli::SortOrder;
use crate::error::AppError;
use crate::model::{ProductSummary, SearchResult};
use crate::scraper::AmazonClient;
use crate::scraper::helpers::{clean_text, parse_price, parse_rating, parse_review_count};
use scraper::{Html, Selector};
use tracing::debug;

pub async fn search(
    client: &AmazonClient,
    query: &str,
    limit: u32,
    sort: SortOrder,
) -> Result<SearchResult, AppError> {
    let mut all_products = Vec::new();
    let mut total_results: Option<u64> = None;
    let mut page = 1;

    while (all_products.len() as u32) < limit {
        let url = build_search_url(query, sort, page);
        let html = client.fetch_html(&url).await?;
        let document = Html::parse_document(&html);

        if page == 1 {
            total_results = parse_total_results(&document);
        }

        let products = parse_search_results(&document);
        if products.is_empty() {
            break;
        }

        all_products.extend(products);
        page += 1;

        if page > 5 {
            break;
        }
    }

    all_products.truncate(limit as usize);

    Ok(SearchResult {
        query: query.to_string(),
        total_results,
        products: all_products,
    })
}

fn build_search_url(query: &str, sort: SortOrder, page: u32) -> String {
    let encoded_query = query.replace(' ', "+");
    let mut url = format!("https://www.amazon.de/s?k={encoded_query}");

    if let Some(sort_param) = sort.as_url_param() {
        url.push_str(&format!("&s={sort_param}"));
    }

    if page > 1 {
        url.push_str(&format!("&page={page}"));
    }

    url
}

fn parse_total_results(document: &Html) -> Option<u64> {
    let sel = Selector::parse("div.s-breadcrumb .a-text-bold, span.rush-component[data-component-type='s-result-info-bar'] .a-text-bold").ok()?;

    for el in document.select(&sel) {
        let text = el.text().collect::<String>();
        let cleaned = clean_text(&text);
        if let Some(count) = extract_result_count(&cleaned) {
            return Some(count);
        }
    }

    let bar_sel =
        Selector::parse("div[data-component-type='s-result-info-bar'] span, div.s-breadcrumb span")
            .ok()?;
    for el in document.select(&bar_sel) {
        let text = el.text().collect::<String>();
        let cleaned = clean_text(&text);
        if (cleaned.contains("Ergebnis") || cleaned.contains("result"))
            && let Some(count) = extract_result_count(&cleaned)
        {
            return Some(count);
        }
    }

    None
}

fn extract_result_count(text: &str) -> Option<u64> {
    let re = regex::Regex::new(r"(?:von\s+(?:mehr\s+als\s+)?|of\s+(?:over\s+)?)([\d.]+)").ok()?;
    let caps = re.captures(text)?;
    let num_str = caps.get(1)?.as_str().replace('.', "");
    num_str.parse::<u64>().ok()
}

fn parse_search_results(document: &Html) -> Vec<ProductSummary> {
    let container_sel = Selector::parse("div[data-component-type='s-search-result']").unwrap();
    let mut products = Vec::new();

    for result in document.select(&container_sel) {
        let asin = match result.value().attr("data-asin") {
            Some(a) if !a.is_empty() => a.to_string(),
            _ => continue,
        };

        let name = extract_title(&result);
        if name.is_empty() {
            debug!("Skipping result with no title for ASIN {asin}");
            continue;
        }

        let (price, original_price) = extract_prices(&result);
        let rating = extract_rating(&result);
        let review_count = extract_review_count(&result);
        let is_prime = check_prime(&result);
        let image_url = extract_image(&result);
        let url = format!("https://www.amazon.de/dp/{asin}");

        products.push(ProductSummary {
            asin,
            name,
            price,
            original_price,
            currency: "EUR".to_string(),
            rating,
            review_count,
            url,
            is_prime,
            image_url,
        });
    }

    products
}

fn extract_title(el: &scraper::ElementRef) -> String {
    if let Ok(sel) = Selector::parse("h2 a span")
        && let Some(title_el) = el.select(&sel).next()
    {
        let text = clean_text(&title_el.text().collect::<String>());
        if !text.is_empty() {
            return text;
        }
    }

    if let Ok(sel) = Selector::parse("h2 span")
        && let Some(title_el) = el.select(&sel).next()
    {
        let text = clean_text(&title_el.text().collect::<String>());
        if !text.is_empty() {
            return text;
        }
    }

    String::new()
}

fn extract_prices(el: &scraper::ElementRef) -> (Option<f64>, Option<f64>) {
    let mut current_price = None;
    let mut original_price = None;

    if let Ok(sel) = Selector::parse("span.a-price:not([data-a-strike]) span.a-offscreen")
        && let Some(price_el) = el.select(&sel).next()
    {
        let text = price_el.text().collect::<String>();
        current_price = parse_price(&text);
    }

    if current_price.is_none()
        && let Ok(sel) = Selector::parse("span.a-price span.a-offscreen")
        && let Some(price_el) = el.select(&sel).next()
    {
        let text = price_el.text().collect::<String>();
        current_price = parse_price(&text);
    }

    if let Ok(sel) = Selector::parse("span.a-price[data-a-strike] span.a-offscreen")
        && let Some(price_el) = el.select(&sel).next()
    {
        let text = price_el.text().collect::<String>();
        original_price = parse_price(&text);
    }

    if original_price.is_none()
        && let Ok(sel) = Selector::parse("span.a-text-price span.a-offscreen")
        && let Some(price_el) = el.select(&sel).next()
    {
        let text = price_el.text().collect::<String>();
        original_price = parse_price(&text);
    }

    (current_price, original_price)
}

fn extract_rating(el: &scraper::ElementRef) -> Option<f64> {
    if let Ok(sel) = Selector::parse("span.a-icon-alt") {
        for rating_el in el.select(&sel) {
            let text = rating_el.text().collect::<String>();
            if text.contains("Stern") || text.contains("star") {
                return parse_rating(&text);
            }
        }
    }
    None
}

fn extract_review_count(el: &scraper::ElementRef) -> Option<u32> {
    // Try aria-label on the review link (e.g., "309 Bewertungen")
    if let Ok(sel) = Selector::parse("a[href*='customerReviews'][aria-label]")
        && let Some(link) = el.select(&sel).next()
        && let Some(label) = link.value().attr("aria-label")
        && let Some(count) = parse_review_count(label)
    {
        return Some(count);
    }
    // Try span text inside review link (e.g., "(309)")
    if let Ok(sel) = Selector::parse(
        "a[href*='customerReviews'] span.s-underline-text, a[href*='customerReviews'] span.a-size-mini, a[href*='customerReviews'] span.a-size-base",
    ) {
        for count_el in el.select(&sel) {
            let text = count_el.text().collect::<String>();
            let cleaned = clean_text(&text);
            if let Some(count) = parse_review_count(&cleaned)
                && count > 0
            {
                return Some(count);
            }
        }
    }
    None
}

fn check_prime(el: &scraper::ElementRef) -> bool {
    Selector::parse("i.a-icon-prime, span.a-icon-prime")
        .ok()
        .is_some_and(|sel| el.select(&sel).next().is_some())
}

fn extract_image(el: &scraper::ElementRef) -> Option<String> {
    if let Ok(sel) = Selector::parse("img.s-image")
        && let Some(img) = el.select(&sel).next()
    {
        return img.value().attr("src").map(|s| s.to_string());
    }
    None
}
