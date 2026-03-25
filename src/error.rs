use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Network error: {0}")]
    Network(#[from] rquest::Error),

    #[error("API error: {0}")]
    Api(String),

    #[error("Rate limited. Please wait and try again.")]
    RateLimited,

    #[error("Product not found: {0}")]
    NotFound(String),

    #[error("Cache error: {0}")]
    Cache(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Amazon returned a CAPTCHA page. Try again later or reduce request frequency.")]
    CaptchaBlocked,
}
