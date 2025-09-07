use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Client;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::collections::HashMap;
use tracing::{debug, error, info, warn};

use common::{
    errors::Result,
    models::NormalizedFundingRate,
    types::{FundingIndexSnapshot, FundingPayment, FundingRate, MarketData, TokenPrice},
};

use crate::adapter::ExchangeAdapter;
use super::types::{
    ParadexFundingData, ParadexMarket, ParadexMarketSummary, ParadexResponse,
};
use super::utils;

pub struct ParadexAdapter {
    client: Client,
    base_url: String,
    ws_url: String,
}

impl ParadexAdapter {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            base_url: "https://api.prod.paradex.trade/v1".to_string(),
            ws_url: "wss://ws.api.prod.paradex.trade/v1".to_string(),
        }
    }

    async fn fetch_markets(&self) -> anyhow::Result<Vec<ParadexMarket>> {
        let url = format!("{}/markets", self.base_url);
        debug!("Fetching markets from: {}", url);

        let response = self.client.get(&url).send().await?;
        
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await?;
            return Err(anyhow::anyhow!("Failed to fetch markets: {} - {}", status, text));
        }

        let data: ParadexResponse<ParadexMarket> = response.json().await?;
        
        // Filter for perpetual markets only
        let perp_markets: Vec<ParadexMarket> = data
            .results
            .into_iter()
            .filter(|m| utils::is_perpetual_market(&m.market_type, &m.symbol))
            .collect();

        info!("Found {} perpetual markets on Paradex", perp_markets.len());
        Ok(perp_markets)
    }

    async fn fetch_funding_data(
        &self,
        market: &str,
        limit: usize,
    ) -> anyhow::Result<Vec<ParadexFundingData>> {
        let url = format!("{}/funding/data", self.base_url);
        debug!("Fetching funding data for {} from: {}", market, url);

        let response = self
            .client
            .get(&url)
            .query(&[("market", market), ("page_size", &limit.to_string())])
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await?;
            return Err(anyhow::anyhow!(
                "Failed to fetch funding data for {}: {} - {}",
                market,
                status,
                text
            ));
        }

        let data: ParadexResponse<ParadexFundingData> = response.json().await?;
        Ok(data.results)
    }

    async fn fetch_market_summary(&self) -> anyhow::Result<Vec<ParadexMarketSummary>> {
        let url = format!("{}/markets/summary", self.base_url);
        debug!("Fetching market summary from: {}", url);

        let response = self.client
            .get(&url)
            .query(&[("market", "ALL")])
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await?;
            return Err(anyhow::anyhow!(
                "Failed to fetch market summary: {} - {}",
                status,
                text
            ));
        }

        let data: ParadexResponse<ParadexMarketSummary> = response.json().await?;
        
        // Filter for perpetual markets
        let perp_summaries: Vec<ParadexMarketSummary> = data
            .results
            .into_iter()
            .filter(|s| s.symbol.ends_with("-PERP"))
            .collect();

        Ok(perp_summaries)
    }
}

#[async_trait]
impl ExchangeAdapter for ParadexAdapter {
    fn name(&self) -> &str {
        "Paradex"
    }

    async fn get_supported_tokens(&self) -> Result<Vec<String>> {
        let markets = self.fetch_markets().await?;
        
        let mut tokens = Vec::new();
        
        for market in markets {
            if let Some(symbol) = utils::extract_token_symbol(&market.symbol) {
                if !tokens.contains(&symbol) {
                    tokens.push(symbol);
                }
            }
        }
        
        info!("Found {} unique tokens on Paradex", tokens.len());
        Ok(tokens)
    }

    async fn get_current_funding_rates(&self) -> Result<Vec<FundingRate>> {
        let summaries = self.fetch_market_summary().await?;
        let mut funding_rates = Vec::new();
        let now = Utc::now();

        for summary in summaries {
            if let Some(token_symbol) = utils::extract_token_symbol(&summary.symbol) {
                match summary.funding_rate_decimal() {
                    Ok(rate_8h) => {
                        // Paradex provides 8-hour funding rates
                        let rate_1h = utils::normalize_funding_rate(rate_8h, dec!(1));
                        let rate_apr = utils::calculate_apr_from_8h_rate(rate_8h);
                        
                        let funding_rate = FundingRate {
                            token_symbol: token_symbol.clone(),
                            exchange_symbol: summary.symbol.clone(),
                            rate_8h,
                            rate_1h,
                            rate_apr,
                            next_payment_time: None, // Continuous funding
                            timestamp: now,
                            mark_price: summary.mark_price_decimal().ok(),
                            index_price: None,
                            open_interest: summary.open_interest_decimal().ok(),
                            volume_24h: summary.volume_24h_decimal().ok(),
                        };
                        
                        funding_rates.push(funding_rate);
                    }
                    Err(e) => {
                        warn!(
                            "Failed to parse funding rate for {}: {}",
                            summary.symbol, e
                        );
                    }
                }
            }
        }

        info!(
            "Retrieved {} funding rates from Paradex",
            funding_rates.len()
        );
        Ok(funding_rates)
    }

    async fn get_historical_funding_payments(
        &self,
        _start_time: DateTime<Utc>,
        _end_time: DateTime<Utc>,
    ) -> Result<Vec<FundingPayment>> {
        // Paradex uses continuous funding, not discrete payments
        Ok(Vec::new())
    }

    async fn get_funding_index_snapshots(
        &self,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<FundingIndexSnapshot>> {
        // For now, fetch recent data for all markets
        // In production, this would filter by time range
        let markets = self.fetch_markets().await?;
        let mut all_snapshots = Vec::new();
        
        for market in markets.iter().take(5) { // Limit to avoid rate limiting
            if let Some(token_symbol) = utils::extract_token_symbol(&market.symbol) {
                let funding_data = self.fetch_funding_data(&market.symbol, 10).await
                    .unwrap_or_else(|_| Vec::new());
                for data in funding_data {
                    let timestamp = DateTime::from_timestamp(data.created_at / 1000, 0)
                        .unwrap_or_else(|| Utc::now());
                    
                    // Filter by time range
                    if timestamp >= start_time && timestamp <= end_time {
                        if let Ok(index) = data.funding_index_decimal() {
                            let snapshot = FundingIndexSnapshot {
                                token_symbol: token_symbol.clone(),
                                exchange_symbol: market.symbol.clone(),
                                funding_index: index,
                                funding_premium: data.funding_premium_decimal().ok(),
                                funding_rate: data.funding_rate_decimal().ok(),
                                timestamp,
                            };
                            all_snapshots.push(snapshot);
                        }
                    }
                }
            }
        }
        
        info!("Retrieved {} funding index snapshots from Paradex", all_snapshots.len());
        Ok(all_snapshots)
    }

    async fn get_token_prices(&self) -> Result<Vec<TokenPrice>> {
        let summaries = self.fetch_market_summary().await?;
        let mut prices = Vec::new();
        
        for summary in summaries {
            if let Some(token_symbol) = utils::extract_token_symbol(&summary.symbol) {
                if let Ok(price) = summary.mark_price_decimal() {
                    prices.push(TokenPrice {
                        token_symbol,
                        price,
                        timestamp: Utc::now(),
                    });
                }
            }
        }
        
        Ok(prices)
    }
    
    async fn get_market_data(&self) -> Result<Vec<MarketData>> {
        let summaries = self.fetch_market_summary().await?;
        let mut market_data = Vec::new();
        
        for summary in summaries {
            if let Some(token_symbol) = utils::extract_token_symbol(&summary.symbol) {
                let data = MarketData {
                    token_symbol,
                    exchange_symbol: summary.symbol.clone(),
                    mark_price: summary.mark_price_decimal().ok(),
                    index_price: None, // Paradex doesn't provide in summary
                    open_interest: summary.open_interest_decimal().ok(),
                    volume_24h: summary.volume_24h_decimal().ok(),
                    bid_price: summary.bid.parse().ok(),
                    ask_price: summary.ask.parse().ok(),
                    timestamp: Utc::now(),
                };
                market_data.push(data);
            }
        }
        
        Ok(market_data)
    }

    async fn get_predicted_funding_rates(&self) -> Result<HashMap<String, Vec<NormalizedFundingRate>>> {
        // Paradex doesn't have predicted rates in the same way as Hyperliquid
        // Current rates are the prediction for continuous funding
        let rates = self.get_current_funding_rates().await?;
        let mut predicted = HashMap::new();
        
        for rate in rates {
            let normalized = NormalizedFundingRate {
                token_symbol: rate.token_symbol.clone(),
                rate_8h: rate.rate_8h,
                rate_1h: rate.rate_1h,
                rate_apr: rate.rate_apr,
                timestamp: rate.timestamp,
            };
            
            predicted.entry(rate.token_symbol)
                .or_insert_with(Vec::new)
                .push(normalized);
        }
        
        Ok(predicted)
    }
    
    fn supports_continuous_funding(&self) -> bool {
        true // Paradex uses continuous funding
    }
    
    fn supports_discrete_funding(&self) -> bool {
        false // Paradex doesn't use discrete funding
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_paradex_adapter_creation() {
        let adapter = ParadexAdapter::new();
        assert_eq!(adapter.exchange_info.name, "Paradex");
        assert_eq!(adapter.exchange_info.funding_type, FundingType::Continuous);
        assert!(adapter.exchange_info.payment_frequency_seconds.is_none());
    }

    #[tokio::test]
    #[ignore] // Requires network access
    async fn test_fetch_markets() {
        let adapter = ParadexAdapter::new();
        let markets = adapter.fetch_markets().await.unwrap();
        assert!(!markets.is_empty());
        
        // Check first market has expected fields
        let first = &markets[0];
        assert!(first.symbol.ends_with("-PERP"));
        assert_eq!(first.settlement_asset, "USDC");
    }

    #[tokio::test]
    #[ignore] // Requires network access
    async fn test_get_current_funding_rates() {
        let adapter = ParadexAdapter::new();
        let rates = adapter.get_current_funding_rates().await.unwrap();
        assert!(!rates.is_empty());
        
        // Check BTC rate exists
        let btc_rate = rates.iter().find(|r| r.token_symbol == "BTC");
        assert!(btc_rate.is_some());
        
        // Verify rate conversions
        if let Some(rate) = btc_rate {
            // 1-hour rate should be 1/8 of 8-hour rate
            let expected_1h = rate.rate_8h / dec!(8);
            assert_eq!(rate.rate_1h, expected_1h);
            
            // APR should be 8h rate * 3 * 365
            let expected_apr = rate.rate_8h * dec!(3) * dec!(365);
            assert_eq!(rate.rate_apr, expected_apr);
        }
    }
}