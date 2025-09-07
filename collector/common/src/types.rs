use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingRate {
    pub timestamp: DateTime<Utc>,
    pub token_symbol: String,
    pub exchange_symbol: String,
    pub rate_8h: Decimal,
    pub rate_1h: Decimal,
    pub rate_apr: Decimal,
    pub next_payment_time: Option<DateTime<Utc>>,
    pub mark_price: Option<Decimal>,
    pub index_price: Option<Decimal>,
    pub open_interest: Option<Decimal>,
    pub volume_24h: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingPayment {
    pub timestamp: DateTime<Utc>,
    pub token_symbol: String,
    pub exchange_symbol: String,
    pub rate: Decimal,
    pub hourly_rate: Option<Decimal>,
    pub payment_amount: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingIndexSnapshot {
    pub timestamp: DateTime<Utc>,
    pub token_symbol: String,
    pub exchange_symbol: String,
    pub funding_index: Decimal,
    pub funding_premium: Option<Decimal>,
    pub funding_rate: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketData {
    pub timestamp: DateTime<Utc>,
    pub token_symbol: String,
    pub exchange_symbol: String,
    pub mark_price: Option<Decimal>,
    pub index_price: Option<Decimal>,
    pub open_interest: Option<Decimal>,
    pub volume_24h: Option<Decimal>,
    pub bid_price: Option<Decimal>,
    pub ask_price: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPrice {
    pub timestamp: DateTime<Utc>,
    pub token_symbol: String,
    pub price: Decimal,
}