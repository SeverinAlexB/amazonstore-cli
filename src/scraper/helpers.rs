use regex::Regex;

/// Trim whitespace and normalize internal spaces.
pub fn clean_text(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Parse a German-format price string into f64.
/// Handles: "29,99 €", "€29,99", "EUR 29,99", "29,99", "1.234,56 €"
pub fn parse_price(text: &str) -> Option<f64> {
    let re = Regex::new(r"(\d[\d.]*,\d{2})").ok()?;
    let caps = re.captures(text)?;
    let price_str = caps.get(1)?.as_str();
    // German format: dots are thousands separators, comma is decimal
    let normalized = price_str.replace('.', "").replace(',', ".");
    normalized.parse::<f64>().ok()
}

/// Parse a rating from text like "4,5 von 5 Sternen" or "4.5 out of 5 stars"
pub fn parse_rating(text: &str) -> Option<f64> {
    let re = Regex::new(r"(\d[,.]?\d?)\s+(?:von|out of)\s+(\d)").ok()?;
    let caps = re.captures(text)?;
    let rating_str = caps.get(1)?.as_str().replace(',', ".");
    rating_str.parse::<f64>().ok()
}

/// Parse review count from text like "1.234 Sternebewertungen" or "1,234 ratings"
pub fn parse_review_count(text: &str) -> Option<u32> {
    let cleaned = clean_text(text);
    let re = Regex::new(r"([\d.,]+)").ok()?;
    let caps = re.captures(&cleaned)?;
    let num_str = caps.get(1)?.as_str();
    // Remove thousands separators (both dot and comma formats)
    let normalized = num_str.replace(['.', ','], "");
    normalized.parse::<u32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_price_german() {
        assert_eq!(parse_price("29,99 €"), Some(29.99));
        assert_eq!(parse_price("€29,99"), Some(29.99));
        assert_eq!(parse_price("1.234,56 €"), Some(1234.56));
        assert_eq!(parse_price("EUR 9,99"), Some(9.99));
        assert_eq!(parse_price("no price"), None);
    }

    #[test]
    fn test_parse_rating() {
        assert_eq!(parse_rating("4,5 von 5 Sternen"), Some(4.5));
        assert_eq!(parse_rating("4.5 out of 5 stars"), Some(4.5));
        assert_eq!(parse_rating("3 von 5 Sternen"), Some(3.0));
    }

    #[test]
    fn test_parse_review_count() {
        assert_eq!(parse_review_count("1.234 Sternebewertungen"), Some(1234));
        assert_eq!(parse_review_count("42 Sternebewertungen"), Some(42));
        assert_eq!(parse_review_count("12.345"), Some(12345));
    }

    #[test]
    fn test_clean_text() {
        assert_eq!(clean_text("  hello   world  "), "hello world");
        assert_eq!(clean_text("\n\t  foo  \n bar \t"), "foo bar");
    }
}
