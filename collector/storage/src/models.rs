use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct DbExchange {
    pub id: i32,
    pub name: String,
    pub funding_type: String,
    pub payment_frequency_seconds: Option<i32>,
    pub api_url: String,
    pub ws_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct DbToken {
    pub id: i32,
    pub symbol: String,
    pub name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct DbExchangeToken {
    pub id: i32,
    pub exchange_id: i32,
    pub token_id: i32,
    pub exchange_symbol: String,
    pub asset_id: Option<i32>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct DbFundingPayment {
    pub time: DateTime<Utc>,
    pub exchange_id: i32,
    pub token_id: i32,
    pub rate: Decimal,
    pub hourly_rate: Option<Decimal>,
    pub payment_amount: Option<Decimal>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct DbFundingIndexSnapshot {
    pub time: DateTime<Utc>,
    pub exchange_id: i32,
    pub token_id: i32,
    pub funding_index: Decimal,
    pub funding_premium: Option<Decimal>,
    pub funding_rate: Option<Decimal>,
    pub mark_price: Option<Decimal>,
    pub oracle_price: Option<Decimal>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct DbFundingRateCurrent {
    pub time: DateTime<Utc>,
    pub exchange_id: i32,
    pub token_id: i32,
    pub rate_8h: Decimal,
    pub rate_1h: Decimal,
    pub rate_apr: Decimal,
    pub next_payment_time: Option<DateTime<Utc>>,
    pub premium: Option<Decimal>,
    pub mark_price: Option<Decimal>,
    pub index_price: Option<Decimal>,
    pub created_at: DateTime<Utc>,
}