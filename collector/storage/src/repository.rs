use anyhow::Result;
use sqlx::PgPool;
use std::collections::HashMap;
use tracing::{debug, info};

use common::types::{FundingRate, FundingPayment, FundingIndexSnapshot};
use crate::models::*;

pub struct FundingRepository {
    pool: PgPool,
}

impl FundingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // Get exchange by name
    pub async fn get_exchange_by_name(&self, name: &str) -> Result<Option<DbExchange>> {
        let exchange = sqlx::query_as::<_, DbExchange>(
            "SELECT * FROM exchanges WHERE name = $1"
        )
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(exchange)
    }

    // Get or create token
    pub async fn get_or_create_token(&self, symbol: &str) -> Result<DbToken> {
        // Try to get existing token
        if let Some(token) = sqlx::query_as::<_, DbToken>(
            "SELECT * FROM tokens WHERE symbol = $1"
        )
        .bind(symbol)
        .fetch_optional(&self.pool)
        .await? {
            return Ok(token);
        }
        
        // Create new token
        let token = sqlx::query_as::<_, DbToken>(
            "INSERT INTO tokens (symbol) VALUES ($1) 
             ON CONFLICT (symbol) DO UPDATE SET symbol = EXCLUDED.symbol
             RETURNING *"
        )
        .bind(symbol)
        .fetch_one(&self.pool)
        .await?;
        
        info!("Created new token: {}", symbol);
        Ok(token)
    }

    // Store current funding rates
    pub async fn store_funding_rates(&self, exchange_name: &str, rates: Vec<FundingRate>) -> Result<()> {
        let exchange = self.get_exchange_by_name(exchange_name).await?
            .ok_or_else(|| anyhow::anyhow!("Exchange {} not found", exchange_name))?;
        
        for rate in &rates {
            // Get or create token
            let token = self.get_or_create_token(&rate.token_symbol).await?;
            
            // Ensure exchange-token mapping exists
            sqlx::query(
                "INSERT INTO exchange_tokens (exchange_id, token_id, exchange_symbol) 
                 VALUES ($1, $2, $3)
                 ON CONFLICT (exchange_id, token_id) 
                 DO UPDATE SET exchange_symbol = EXCLUDED.exchange_symbol, is_active = true"
            )
            .bind(exchange.id)
            .bind(token.id)
            .bind(&rate.exchange_symbol)
            .execute(&self.pool)
            .await?;
            
            // Insert funding rate
            sqlx::query(
                "INSERT INTO funding_rates_current 
                 (time, exchange_id, token_id, rate_8h, rate_1h, rate_apr, 
                  next_payment_time, mark_price, index_price)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"
            )
            .bind(rate.timestamp)
            .bind(exchange.id)
            .bind(token.id)
            .bind(rate.rate_8h)
            .bind(rate.rate_1h)
            .bind(rate.rate_apr)
            .bind(rate.next_payment_time)
            .bind(rate.mark_price)
            .bind(rate.index_price)
            .execute(&self.pool)
            .await?;
            
            debug!("Stored funding rate for {} on {}", rate.token_symbol, exchange_name);
        }
        
        info!("Stored {} funding rates for {}", rates.len(), exchange_name);
        Ok(())
    }

    // Store funding payments (for discrete exchanges like Hyperliquid)
    pub async fn store_funding_payments(
        &self, 
        exchange_name: &str, 
        payments: Vec<FundingPayment>
    ) -> Result<()> {
        let exchange = self.get_exchange_by_name(exchange_name).await?
            .ok_or_else(|| anyhow::anyhow!("Exchange {} not found", exchange_name))?;
        
        for payment in &payments {
            let token = self.get_or_create_token(&payment.token_symbol).await?;
            
            sqlx::query(
                "INSERT INTO funding_payments 
                 (time, exchange_id, token_id, rate, hourly_rate, payment_amount)
                 VALUES ($1, $2, $3, $4, $5, $6)
                 ON CONFLICT (time, exchange_id, token_id) DO NOTHING"
            )
            .bind(payment.timestamp)
            .bind(exchange.id)
            .bind(token.id)
            .bind(payment.rate)
            .bind(payment.hourly_rate)
            .bind(payment.payment_amount)
            .execute(&self.pool)
            .await?;
        }
        
        info!("Stored {} funding payments for {}", payments.len(), exchange_name);
        Ok(())
    }

    // Store funding index snapshots (for continuous exchanges like Paradex)
    pub async fn store_funding_index_snapshots(
        &self,
        exchange_name: &str,
        snapshots: Vec<FundingIndexSnapshot>,
    ) -> Result<()> {
        let exchange = self.get_exchange_by_name(exchange_name).await?
            .ok_or_else(|| anyhow::anyhow!("Exchange {} not found", exchange_name))?;
        
        for snapshot in &snapshots {
            let token = self.get_or_create_token(&snapshot.token_symbol).await?;
            
            sqlx::query(
                "INSERT INTO funding_index_snapshots 
                 (time, exchange_id, token_id, funding_index, funding_premium, funding_rate)
                 VALUES ($1, $2, $3, $4, $5, $6)
                 ON CONFLICT (time, exchange_id, token_id) DO NOTHING"
            )
            .bind(snapshot.timestamp)
            .bind(exchange.id)
            .bind(token.id)
            .bind(snapshot.funding_index)
            .bind(snapshot.funding_premium)
            .bind(snapshot.funding_rate)
            .execute(&self.pool)
            .await?;
        }
        
        info!("Stored {} funding index snapshots for {}", snapshots.len(), exchange_name);
        Ok(())
    }
    
    // Get token mapping for exchange adapters
    pub async fn get_token_mapping(&self) -> Result<HashMap<String, i32>> {
        let tokens = sqlx::query_as::<_, DbToken>(
            "SELECT * FROM tokens"
        )
        .fetch_all(&self.pool)
        .await?;
        
        let mut mapping = HashMap::new();
        for token in tokens {
            mapping.insert(token.symbol.clone(), token.id);
        }
        
        info!("Loaded {} tokens into mapping", mapping.len());
        Ok(mapping)
    }
}