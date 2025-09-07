use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedFundingRate {
    pub token_symbol: String,
    pub rate_8h: Decimal,
    pub rate_1h: Decimal,
    pub rate_apr: Decimal,
    pub timestamp: DateTime<Utc>,
}