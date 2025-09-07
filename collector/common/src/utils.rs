use chrono::{DateTime, Duration, DurationRound, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal_macros::dec;

pub fn calculate_apr_from_hourly(hourly_rate: Decimal) -> Decimal {
    hourly_rate * dec!(24) * dec!(365)
}

pub fn calculate_apr_from_8h(rate_8h: Decimal) -> Decimal {
    (rate_8h / dec!(8)) * dec!(24) * dec!(365)
}

pub fn calculate_hourly_from_8h(rate_8h: Decimal) -> Decimal {
    rate_8h / dec!(8)
}

pub fn basis_points_difference(rate1: Decimal, rate2: Decimal) -> i32 {
    let diff = (rate1 - rate2).abs();
    (diff * dec!(10000)).round().to_i32().unwrap_or(0)
}

pub fn next_funding_time_hyperliquid(current_time: DateTime<Utc>) -> DateTime<Utc> {
    // Hyperliquid pays on the hour
    let next_hour = current_time
        .duration_trunc(Duration::hours(1))
        .expect("Failed to truncate to hour")
        + Duration::hours(1);
    next_hour
}

pub fn time_until_next_funding(next_funding: DateTime<Utc>) -> Duration {
    let now = Utc::now();
    if next_funding > now {
        next_funding - now
    } else {
        Duration::zero()
    }
}

pub fn normalize_symbol(symbol: &str) -> String {
    // Remove suffixes like -USD-PERP, -PERP, etc.
    symbol
        .split('-')
        .next()
        .unwrap_or(symbol)
        .to_uppercase()
}

pub fn format_decimal(value: Decimal, precision: u32) -> String {
    format!("{:.prec$}", value, prec = precision as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    
    #[test]
    fn test_calculate_apr() {
        let hourly_rate = dec!(0.01); // 1% per hour
        let apr = calculate_apr_from_hourly(hourly_rate);
        assert_eq!(apr, dec!(87.60)); // 87.6% APR
    }
    
    #[test]
    fn test_basis_points() {
        let rate1 = dec!(0.05); // 5%
        let rate2 = dec!(0.03); // 3%
        let bps = basis_points_difference(rate1, rate2);
        assert_eq!(bps, 200); // 200 basis points
    }
    
    #[test]
    fn test_normalize_symbol() {
        assert_eq!(normalize_symbol("BTC-USD-PERP"), "BTC");
        assert_eq!(normalize_symbol("ETH-PERP"), "ETH");
        assert_eq!(normalize_symbol("SOL"), "SOL");
    }
}