use async_trait::async_trait;
use chrono::{DateTime, Duration, Timelike, Utc};
use common::{
    errors::{CollectorError, Result},
    models::NormalizedFundingRate,
    types::{FundingIndexSnapshot, FundingPayment, FundingRate, MarketData, TokenPrice},
    utils,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::collections::HashMap;
use std::str::FromStr;
use tracing::{debug, info, warn};

use super::client::HyperliquidClient;
use crate::adapter::ExchangeAdapter;

pub struct HyperliquidAdapter {
    client: HyperliquidClient,
    exchange_id: i32,
    token_mapping: HashMap<String, i32>, // symbol -> token_id
}

impl HyperliquidAdapter {
    pub fn new(api_url: String, ws_url: String, exchange_id: i32) -> Result<Self> {
        let client = HyperliquidClient::new(api_url, ws_url)?;
        Ok(Self {
            client,
            exchange_id,
            token_mapping: HashMap::new(),
        })
    }
    
    pub fn with_token_mapping(mut self, mapping: HashMap<String, i32>) -> Self {
        self.token_mapping = mapping;
        self
    }
    
    fn get_token_id(&self, symbol: &str) -> Result<i32> {
        self.token_mapping
            .get(symbol)
            .copied()
            .ok_or_else(|| CollectorError::ExchangeApi(format!("Token {} not mapped", symbol)))
    }
}

#[async_trait]
impl ExchangeAdapter for HyperliquidAdapter {
    fn name(&self) -> &str {
        "Hyperliquid"
    }
    
    async fn get_current_funding_rates(&self) -> Result<Vec<FundingRate>> {
        info!("Fetching current funding rates from Hyperliquid");
        
        let response = self.client.get_meta_and_asset_contexts().await?;
        let meta = response.0;
        let contexts = response.1;
        
        let mut rates = Vec::new();
        let now = Utc::now();
        
        // The next funding time for Hyperliquid is always at the top of the next hour
        let next_hour = now
            .with_minute(0)
            .and_then(|dt| dt.with_second(0))
            .and_then(|dt| dt.with_nanosecond(0))
            .map(|dt| dt + Duration::hours(1))
            .unwrap_or(now + Duration::hours(1));
        
        for (i, ctx) in contexts.iter().enumerate() {
            if i >= meta.universe.len() {
                continue;
            }
            
            let asset = &meta.universe[i];
            let symbol = &asset.name;
            
            // Skip unmapped tokens
            if self.get_token_id(symbol).is_err() {
                debug!("Skipping unmapped token: {}", symbol);
                continue;
            }
            
            // Skip if funding is null (might be a new or inactive market)
            let funding_str = match &ctx.funding {
                Some(f) => f,
                None => {
                    debug!("Skipping {} - no funding data", symbol);
                    continue;
                }
            };
            
            let funding_rate = match Decimal::from_str(funding_str) {
                Ok(rate) => rate,
                Err(e) => {
                    warn!("Failed to parse funding rate for {}: {}", symbol, e);
                    continue;
                }
            };
            
            // The funding rate from Hyperliquid is hourly
            let rate_1h = funding_rate;
            let rate_8h = rate_1h * Decimal::from(8);
            let rate_apr = utils::calculate_apr_from_hourly(rate_1h);
            
            let mark_price = ctx.mark_px.as_ref().and_then(|p| Decimal::from_str(p).ok());
            let open_interest = ctx.open_interest.as_ref().and_then(|p| Decimal::from_str(p).ok());
            let volume_24h = ctx.day_ntl_vlm.as_ref().and_then(|p| Decimal::from_str(p).ok());
            let oracle_price = ctx.oracle_px.as_ref().and_then(|p| Decimal::from_str(p).ok());
            
            rates.push(FundingRate {
                timestamp: now,
                token_symbol: symbol.clone(),
                exchange_symbol: symbol.clone(),
                rate_8h,
                rate_1h,
                rate_apr,
                next_payment_time: Some(next_hour),
                mark_price,
                index_price: oracle_price,  // Oracle price can serve as index price
                open_interest,
                volume_24h,
            });
        }
        
        info!("Fetched {} funding rates from Hyperliquid", rates.len());
        Ok(rates)
    }
    
    async fn get_historical_funding_payments(
        &self,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<FundingPayment>> {
        info!("Fetching historical funding payments from Hyperliquid");
        
        let meta = self.client.get_meta_and_asset_contexts().await?.0;
        let mut all_payments = Vec::new();
        
        for asset in meta.universe.iter() {
            let symbol = &asset.name;
            
            // Skip unmapped tokens
            if self.get_token_id(symbol).is_err() {
                debug!("Skipping unmapped token: {}", symbol);
                continue;
            }
            
            match self.client.get_funding_history(symbol, start_time, end_time).await {
                Ok(history) => {
                    for item in history {
                        let time = DateTime::from_timestamp_millis(item.time)
                            .ok_or_else(|| CollectorError::Parse("Invalid timestamp".to_string()))?;
                        
                        let rate = Decimal::from_str(&item.funding_rate)
                            .map_err(|e| CollectorError::Parse(format!("Invalid funding rate: {}", e)))?;
                        
                        // The funding_rate from history is the 8-hour rate
                        let hourly_rate = rate / Decimal::from(8);
                        
                        all_payments.push(FundingPayment {
                            timestamp: time,
                            token_symbol: symbol.clone(),
                            exchange_symbol: symbol.clone(),
                            rate, // 8-hour rate
                            hourly_rate: Some(hourly_rate),
                            payment_amount: None,
                        });
                    }
                }
                Err(e) => {
                    warn!("Failed to fetch funding history for {}: {}", symbol, e);
                }
            }
        }
        
        info!("Fetched {} historical funding payments", all_payments.len());
        Ok(all_payments)
    }
    
    async fn get_funding_index_snapshots(
        &self,
        _start_time: DateTime<Utc>,
        _end_time: DateTime<Utc>,
    ) -> Result<Vec<FundingIndexSnapshot>> {
        // Hyperliquid doesn't have continuous funding, so no index snapshots
        Ok(Vec::new())
    }
    
    async fn get_token_prices(&self) -> Result<Vec<TokenPrice>> {
        info!("Fetching token prices from Hyperliquid");
        
        let mids = self.client.get_all_mids().await?;
        let mut prices = Vec::new();
        let now = Utc::now();
        
        for (symbol, price_str) in mids.mids.iter() {
            let price = Decimal::from_str(price_str)
                .map_err(|e| CollectorError::Parse(format!("Invalid price: {}", e)))?;
            
            prices.push(TokenPrice {
                token_symbol: symbol.clone(),
                price,
                timestamp: now,
            });
        }
        
        Ok(prices)
    }
    
    async fn get_market_data(&self) -> Result<Vec<MarketData>> {
        info!("Fetching market data from Hyperliquid");
        
        let response = self.client.get_meta_and_asset_contexts().await?;
        let meta = response.0;
        let contexts = response.1;
        
        let mut market_data = Vec::new();
        let now = Utc::now();
        
        for (i, ctx) in contexts.iter().enumerate() {
            if i >= meta.universe.len() {
                continue;
            }
            
            let asset = &meta.universe[i];
            let symbol = &asset.name;
            
            // Skip unmapped tokens
            if self.get_token_id(symbol).is_err() {
                continue;
            }
            
            let volume_24h = ctx.day_ntl_vlm.as_ref().and_then(|v| Decimal::from_str(v).ok());
            let open_interest = ctx.open_interest.as_ref().and_then(|v| Decimal::from_str(v).ok());
            
            // Extract bid/ask from impact prices if available
            let (bid_price, ask_price) = match &ctx.impact_pxs {
                Some(prices) if prices.len() >= 2 => (
                    Decimal::from_str(&prices[0]).ok(),
                    Decimal::from_str(&prices[1]).ok(),
                ),
                _ => (None, None),
            };
            
            market_data.push(MarketData {
                timestamp: now,
                token_symbol: asset.name.clone(),
                exchange_symbol: asset.name.clone(),
                mark_price: ctx.mark_px.as_ref().and_then(|p| Decimal::from_str(p).ok()),
                index_price: None,
                open_interest,
                volume_24h,
                bid_price,
                ask_price,
            });
        }
        
        Ok(market_data)
    }
    
    async fn get_predicted_funding_rates(&self) -> Result<HashMap<String, Vec<NormalizedFundingRate>>> {
        info!("Fetching predicted funding rates from Hyperliquid");
        
        // Use the same data as current funding rates since they're essentially predictions
        let response = self.client.get_meta_and_asset_contexts().await?;
        let meta = response.0;
        let contexts = response.1;
        let mut result = HashMap::new();
        let now = Utc::now();
        
        for (i, ctx) in contexts.iter().enumerate() {
            if i >= meta.universe.len() {
                continue;
            }
            
            let asset = &meta.universe[i];
            let symbol = &asset.name;
            
            // Skip unmapped tokens
            if self.get_token_id(symbol).is_err() {
                continue;
            }
            
            // Skip if funding is null
            let funding_str = match &ctx.funding {
                Some(f) => f,
                None => continue,
            };
            
            let funding_rate = match Decimal::from_str(funding_str) {
                Ok(rate) => rate,
                Err(_) => continue,
            };
            
            // The funding rate from Hyperliquid is hourly
            let rate_1h = funding_rate;
            let rate_8h = rate_1h * Decimal::from(8);
            let rate_apr = utils::calculate_apr_from_hourly(rate_1h);
            
            let normalized = NormalizedFundingRate {
                token_symbol: symbol.clone(),
                rate_8h,
                rate_1h,
                rate_apr,
                timestamp: now,
            };
            
            result.entry(symbol.clone())
                .or_insert_with(Vec::new)
                .push(normalized);
        }
        
        Ok(result)
    }
    
    async fn get_supported_tokens(&self) -> Result<Vec<String>> {
        let meta = self.client.get_meta_and_asset_contexts().await?.0;
        Ok(meta.universe.iter().map(|a| a.name.clone()).collect())
    }
    
    fn supports_continuous_funding(&self) -> bool {
        false
    }
    
    fn supports_discrete_funding(&self) -> bool {
        true
    }
}