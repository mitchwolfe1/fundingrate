use anyhow::Context;
use chrono::{DateTime, Utc};
use common::errors::{CollectorError, Result};
use reqwest::{Client, Response};
use serde_json::json;
use std::time::Duration;
use tracing::{debug, error, warn};

use super::types::*;

pub struct HyperliquidClient {
    client: Client,
    base_url: String,
    ws_url: String,
}

impl HyperliquidClient {
    pub fn new(api_url: String, ws_url: String) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| CollectorError::Config(format!("Failed to build HTTP client: {}", e)))?;
        
        Ok(Self {
            client,
            base_url: api_url,
            ws_url,
        })
    }
    
    async fn post_info<T: serde::de::DeserializeOwned>(&self, request: &InfoRequest) -> Result<T> {
        let url = format!("{}/info", self.base_url);
        
        debug!("Sending request to Hyperliquid: {:?}", request);
        
        let response = self.client
            .post(&url)
            .json(request)
            .send()
            .await
            .map_err(|e| CollectorError::Network(e.to_string()))?;
        
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(CollectorError::ExchangeApi(
                format!("Hyperliquid HTTP {}: {}", status, text)
            ));
        }
        
        // Get the response text first for debugging
        let text = response.text().await
            .map_err(|e| CollectorError::Network(e.to_string()))?;
        
        // Try to parse the JSON
        serde_json::from_str::<T>(&text)
            .map_err(|e| {
                debug!("Failed to parse Hyperliquid response: {}", e);
                debug!("Response text (first 500 chars): {}", &text.chars().take(500).collect::<String>());
                CollectorError::Parse(format!("Failed to parse Hyperliquid response: {}", e))
            })
    }
    
    pub async fn get_meta_and_asset_contexts(&self) -> Result<MetaAndAssetCtxResponse> {
        let request = InfoRequest {
            request_type: "metaAndAssetCtxs".to_string(),
            user: None,
            coin: None,
            start_time: None,
            end_time: None,
        };
        
        self.post_info(&request).await
    }
    
    pub async fn get_funding_history(
        &self,
        coin: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
    ) -> Result<Vec<FundingHistoryItem>> {
        let request = InfoRequest {
            request_type: "fundingHistory".to_string(),
            coin: Some(coin.to_string()),
            start_time: Some(start_time.timestamp_millis()),
            end_time: Some(end_time.timestamp_millis()),
            user: None,
        };
        
        self.post_info(&request).await
    }
    
    // Note: We use metaAndAssetCtxs instead of predictedFundings for funding rates
    // as it provides more consistent data for Hyperliquid's own markets
    
    pub async fn get_all_mids(&self) -> Result<AllMidsResponse> {
        let request = InfoRequest {
            request_type: "allMids".to_string(),
            user: None,
            coin: None,
            start_time: None,
            end_time: None,
        };
        
        self.post_info(&request).await
    }
    
    pub fn ws_url(&self) -> &str {
        &self.ws_url
    }
}