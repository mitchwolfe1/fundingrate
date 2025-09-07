use anyhow::Result;
use chrono::Utc;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{error, info, warn};

use exchanges::{
    adapter::ExchangeAdapter,
    hyperliquid::HyperliquidAdapter,
    paradex::ParadexAdapter,
};
use storage::FundingRepository;

pub struct DataCollector {
    repository: Arc<FundingRepository>,
    hyperliquid: Arc<HyperliquidAdapter>,
    paradex: Arc<ParadexAdapter>,
    collection_interval: Duration,
}

impl DataCollector {
    pub async fn new(pool: PgPool, collection_interval_seconds: u64) -> Result<Self> {
        let repository = Arc::new(FundingRepository::new(pool.clone()));
        
        // Load token mappings from database
        let token_mapping = repository.get_token_mapping().await?;
        
        let hyperliquid = Arc::new(
            HyperliquidAdapter::new(
                "https://api.hyperliquid.xyz".to_string(),
                "wss://api.hyperliquid.xyz/ws".to_string(),
                1, // exchange_id for Hyperliquid
            )?
            .with_token_mapping(token_mapping)
        );
        let paradex = Arc::new(ParadexAdapter::new());
        
        Ok(Self {
            repository,
            hyperliquid,
            paradex,
            collection_interval: Duration::from_secs(collection_interval_seconds),
        })
    }

    pub async fn run(&self) -> Result<()> {
        info!("Starting data collector with {}s interval", self.collection_interval.as_secs());
        
        loop {
            let start = Utc::now();
            info!("Starting collection cycle at {}", start);
            
            // Collect from all exchanges concurrently
            let (hl_result, px_result) = tokio::join!(
                self.collect_hyperliquid_data(),
                self.collect_paradex_data()
            );
            
            // Log results
            if let Err(e) = hl_result {
                error!("Hyperliquid collection failed: {}", e);
            }
            
            if let Err(e) = px_result {
                error!("Paradex collection failed: {}", e);
            }
            
            let elapsed = Utc::now() - start;
            info!("Collection cycle completed in {}ms", elapsed.num_milliseconds());
            
            // Sleep until next collection
            sleep(self.collection_interval).await;
        }
    }

    async fn collect_hyperliquid_data(&self) -> Result<()> {
        info!("Collecting data from Hyperliquid");
        
        // Get current funding rates
        match self.hyperliquid.get_current_funding_rates().await {
            Ok(rates) => {
                info!("Retrieved {} funding rates from Hyperliquid", rates.len());
                if let Err(e) = self.repository.store_funding_rates("Hyperliquid", rates).await {
                    error!("Failed to store Hyperliquid funding rates: {}", e);
                }
            }
            Err(e) => {
                error!("Failed to get Hyperliquid funding rates: {}", e);
            }
        }
        
        // Get market data
        match self.hyperliquid.get_market_data().await {
            Ok(data) => {
                info!("Retrieved {} market data points from Hyperliquid", data.len());
                // Note: We'd need to add store_market_data to repository if we want to save this
            }
            Err(e) => {
                warn!("Failed to get Hyperliquid market data: {}", e);
            }
        }
        
        Ok(())
    }

    async fn collect_paradex_data(&self) -> Result<()> {
        info!("Collecting data from Paradex");
        
        // Get current funding rates
        match self.paradex.get_current_funding_rates().await {
            Ok(rates) => {
                info!("Retrieved {} funding rates from Paradex", rates.len());
                if let Err(e) = self.repository.store_funding_rates("Paradex", rates).await {
                    error!("Failed to store Paradex funding rates: {}", e);
                }
            }
            Err(e) => {
                error!("Failed to get Paradex funding rates: {}", e);
            }
        }
        
        // Get funding index snapshots for continuous funding
        let now = Utc::now();
        let start_time = now - chrono::Duration::minutes(5);
        
        match self.paradex.get_funding_index_snapshots(start_time, now).await {
            Ok(snapshots) => {
                info!("Retrieved {} funding index snapshots from Paradex", snapshots.len());
                if let Err(e) = self.repository.store_funding_index_snapshots("Paradex", snapshots).await {
                    error!("Failed to store Paradex funding index snapshots: {}", e);
                }
            }
            Err(e) => {
                warn!("Failed to get Paradex funding index snapshots: {}", e);
            }
        }
        
        Ok(())
    }

    pub async fn run_once(&self) -> Result<()> {
        info!("Running single collection cycle");
        
        // Collect from all exchanges
        let (hl_result, px_result) = tokio::join!(
            self.collect_hyperliquid_data(),
            self.collect_paradex_data()
        );
        
        hl_result?;
        px_result?;
        
        info!("Single collection cycle completed");
        Ok(())
    }
}