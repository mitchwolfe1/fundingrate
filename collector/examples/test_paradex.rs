use exchanges::paradex::ParadexAdapter;
use exchanges::adapter::ExchangeAdapter;

#[tokio::main]
async fn main() {
    env_logger::init();
    
    let adapter = ParadexAdapter::new();
    
    println!("Testing Paradex Adapter...");
    println!("Exchange: {}", adapter.exchange_info().name);
    println!("Funding Type: {:?}", adapter.exchange_info().funding_type);
    
    // Test 1: Get supported tokens
    println!("\n=== Getting Supported Tokens ===");
    match adapter.get_supported_tokens().await {
        Ok(tokens) => {
            println!("✓ Found {} tokens", tokens.len());
            for token in tokens.iter().take(5) {
                println!("  {}: {}", token.symbol, token.exchange_symbol);
            }
        }
        Err(e) => println!("✗ Error: {}", e),
    }
    
    // Test 2: Get current funding rates
    println!("\n=== Getting Current Funding Rates ===");
    match adapter.get_current_funding_rates().await {
        Ok(rates) => {
            println!("✓ Found {} funding rates", rates.len());
            for rate in rates.iter().take(5) {
                println!("  {}: 8h={:.6}%, 1h={:.6}%, APR={:.2}%", 
                    rate.token_symbol,
                    rate.rate_8h * rust_decimal_macros::dec!(100),
                    rate.rate_1h * rust_decimal_macros::dec!(100),
                    rate.rate_apr * rust_decimal_macros::dec!(100)
                );
            }
        }
        Err(e) => println!("✗ Error: {}", e),
    }
    
    // Test 3: Get funding index snapshots for BTC
    println!("\n=== Getting Funding Index Snapshots for BTC ===");
    match adapter.get_funding_index_snapshots("BTC", 5).await {
        Ok(snapshots) => {
            println!("✓ Found {} snapshots", snapshots.len());
            for snapshot in snapshots.iter() {
                println!("  Index: {}, Rate: {:?}, Time: {}", 
                    snapshot.funding_index,
                    snapshot.funding_rate,
                    snapshot.timestamp
                );
            }
        }
        Err(e) => println!("✗ Error: {}", e),
    }
    
    // Test 4: Get market info for ETH
    println!("\n=== Getting Market Info for ETH ===");
    match adapter.get_market_info("ETH").await {
        Ok(info) => {
            println!("✓ Market: {}", info.exchange_symbol);
            println!("  Active: {}", info.is_active);
            println!("  Settlement: {}", info.settlement_asset);
            if let Some(price) = info.mark_price {
                println!("  Mark Price: ${}", price);
            }
            if let Some(oi) = info.open_interest {
                println!("  Open Interest: {}", oi);
            }
        }
        Err(e) => println!("✗ Error: {}", e),
    }
}