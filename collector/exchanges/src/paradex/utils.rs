use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Calculate funding rate from two funding index snapshots
/// Rate = (index_new - index_old) / time_delta_hours
pub fn calculate_rate_from_index(
    index_old: Decimal,
    index_new: Decimal,
    timestamp_old: DateTime<Utc>,
    timestamp_new: DateTime<Utc>,
) -> anyhow::Result<Decimal> {
    let time_delta = timestamp_new - timestamp_old;
    let hours = Decimal::from(time_delta.num_seconds()) / dec!(3600);
    
    if hours <= dec!(0) {
        return Err(anyhow::anyhow!("Invalid time delta: must be positive"));
    }
    
    let index_delta = index_new - index_old;
    Ok(index_delta / hours)
}

/// Convert Paradex symbol to our standard token symbol
/// e.g., "BTC-USD-PERP" -> "BTC"
pub fn extract_token_symbol(market_symbol: &str) -> Option<String> {
    // Paradex uses format: TOKEN-USD-PERP for perpetuals
    let parts: Vec<&str> = market_symbol.split('-').collect();
    
    if parts.len() >= 3 && parts[1] == "USD" && parts[2] == "PERP" {
        Some(parts[0].to_string())
    } else {
        None
    }
}

/// Normalize Paradex's 8-hour funding rate to different periods
pub fn normalize_funding_rate(
    rate_8h: Decimal,
    target_period_hours: Decimal,
) -> Decimal {
    // Paradex provides 8-hour rates
    // To convert: rate_target = rate_8h * (target_hours / 8)
    rate_8h * (target_period_hours / dec!(8))
}

/// Calculate APR from 8-hour funding rate
pub fn calculate_apr_from_8h_rate(rate_8h: Decimal) -> Decimal {
    // 3 funding periods per day, 365 days per year
    rate_8h * dec!(3) * dec!(365)
}

/// Check if a market is a perpetual future
pub fn is_perpetual_market(market_type: &str, symbol: &str) -> bool {
    market_type == "PERP" || symbol.ends_with("-PERP")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn test_calculate_rate_from_index() {
        let index_old = dec!(1000);
        let index_new = dec!(1001);
        let time_old = Utc::now();
        let time_new = time_old + Duration::hours(8);
        
        let rate = calculate_rate_from_index(index_old, index_new, time_old, time_new).unwrap();
        // Rate should be 1 / 8 = 0.125 per hour
        assert_eq!(rate, dec!(0.125));
    }

    #[test]
    fn test_extract_token_symbol() {
        assert_eq!(extract_token_symbol("BTC-USD-PERP"), Some("BTC".to_string()));
        assert_eq!(extract_token_symbol("ETH-USD-PERP"), Some("ETH".to_string()));
        assert_eq!(extract_token_symbol("INVALID"), None);
    }

    #[test]
    fn test_normalize_funding_rate() {
        let rate_8h = dec!(0.01); // 1% per 8 hours
        
        // Convert to 1-hour rate
        let rate_1h = normalize_funding_rate(rate_8h, dec!(1));
        assert_eq!(rate_1h, dec!(0.00125)); // 0.125% per hour
        
        // Convert to 24-hour rate
        let rate_24h = normalize_funding_rate(rate_8h, dec!(24));
        assert_eq!(rate_24h, dec!(0.03)); // 3% per day
    }

    #[test]
    fn test_calculate_apr() {
        let rate_8h = dec!(0.01); // 1% per 8 hours
        let apr = calculate_apr_from_8h_rate(rate_8h);
        // 0.01 * 3 * 365 = 10.95 (1095%)
        assert_eq!(apr, dec!(10.95));
    }
}