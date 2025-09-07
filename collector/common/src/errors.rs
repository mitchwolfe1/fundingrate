use thiserror::Error;

#[derive(Error, Debug)]
pub enum CollectorError {
    #[error("Network error: {0}")]
    Network(String),
    
    #[error("Parse error: {0}")]
    Parse(String),
    
    #[error("Database error: {0}")]
    Database(String),
    
    #[error("Exchange API error: {0}")]
    ExchangeApi(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, CollectorError>;

impl From<reqwest::Error> for CollectorError {
    fn from(err: reqwest::Error) -> Self {
        CollectorError::Network(err.to_string())
    }
}

impl From<sqlx::Error> for CollectorError {
    fn from(err: sqlx::Error) -> Self {
        CollectorError::Database(err.to_string())
    }
}

impl From<anyhow::Error> for CollectorError {
    fn from(err: anyhow::Error) -> Self {
        CollectorError::ExchangeApi(err.to_string())
    }
}