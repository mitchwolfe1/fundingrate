use async_trait::async_trait;
use chrono::{DateTime, Utc};
use common::{
    errors::Result,
    models::NormalizedFundingRate,
    types::{FundingIndexSnapshot, FundingPayment, FundingRate, MarketData, TokenPrice},
};
use std::collections::HashMap;

#[async_trait]
pub trait ExchangeAdapter: Send + Sync {
    fn name(&self) -> &str;
    
    async fn get_current_funding_rates(&self) -> Result<Vec<FundingRate>>;
    
    async fn get_historical_funding_payments(
        &self,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<FundingPayment>>;
    
    async fn get_funding_index_snapshots(
        &self,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<FundingIndexSnapshot>>;
    
    async fn get_token_prices(&self) -> Result<Vec<TokenPrice>>;
    
    async fn get_market_data(&self) -> Result<Vec<MarketData>>;
    
    async fn get_predicted_funding_rates(&self) -> Result<HashMap<String, Vec<NormalizedFundingRate>>>;
    
    async fn get_supported_tokens(&self) -> Result<Vec<String>>;
    
    fn supports_continuous_funding(&self) -> bool;
    
    fn supports_discrete_funding(&self) -> bool;
}