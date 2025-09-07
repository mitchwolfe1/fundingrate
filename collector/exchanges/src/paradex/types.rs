use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ParadexResponse<T> {
    pub results: Vec<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ParadexMarket {
    pub symbol: String,
    pub market_type: String,
    pub settlement_asset: String,
    pub underlying_asset: String,
    pub base_currency: String,
    pub quote_currency: String,
    pub is_active: bool,
    pub tick_size: String,
    pub step_size: String,
    pub min_order_size: String,
    pub max_order_size: String,
    pub expiry_at: Option<i64>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ParadexFundingData {
    pub market: String,
    pub funding_index: String,
    pub funding_premium: String,
    pub funding_rate: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ParadexMarketSummary {
    pub symbol: String,
    pub mark_price: String,
    pub last_traded_price: String,
    pub bid: String,
    pub ask: String,
    pub volume_24h: String,
    pub total_volume: String,
    pub created_at: i64,
    pub underlying_price: String,
    pub open_interest: String,
    pub funding_rate: String,
    pub price_change_rate_24h: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ParadexPredictedFunding {
    pub market: String,
    pub funding_rate: String,
    pub next_funding_at: i64,
    pub predicted_funding_rate: String,
}

impl ParadexFundingData {
    pub fn funding_index_decimal(&self) -> anyhow::Result<Decimal> {
        self.funding_index.parse::<Decimal>()
            .map_err(|e| anyhow::anyhow!("Failed to parse funding_index: {}", e))
    }

    pub fn funding_premium_decimal(&self) -> anyhow::Result<Decimal> {
        self.funding_premium.parse::<Decimal>()
            .map_err(|e| anyhow::anyhow!("Failed to parse funding_premium: {}", e))
    }

    pub fn funding_rate_decimal(&self) -> anyhow::Result<Decimal> {
        self.funding_rate.parse::<Decimal>()
            .map_err(|e| anyhow::anyhow!("Failed to parse funding_rate: {}", e))
    }
}

impl ParadexMarketSummary {
    pub fn mark_price_decimal(&self) -> anyhow::Result<Decimal> {
        self.mark_price.parse::<Decimal>()
            .map_err(|e| anyhow::anyhow!("Failed to parse mark_price: {}", e))
    }

    pub fn funding_rate_decimal(&self) -> anyhow::Result<Decimal> {
        self.funding_rate.parse::<Decimal>()
            .map_err(|e| anyhow::anyhow!("Failed to parse funding_rate: {}", e))
    }

    pub fn open_interest_decimal(&self) -> anyhow::Result<Decimal> {
        self.open_interest.parse::<Decimal>()
            .map_err(|e| anyhow::anyhow!("Failed to parse open_interest: {}", e))
    }

    pub fn volume_24h_decimal(&self) -> anyhow::Result<Decimal> {
        self.volume_24h.parse::<Decimal>()
            .map_err(|e| anyhow::anyhow!("Failed to parse volume_24h: {}", e))
    }
}