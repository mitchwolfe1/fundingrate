mod scheduler;

use anyhow::Result;
use clap::{Parser, Subcommand};
use sqlx::postgres::PgPoolOptions;
use tracing::{info, error};
use tracing_subscriber;
use std::env;

use scheduler::DataCollector;

#[derive(Parser)]
#[command(name = "funding-collector")]
#[command(about = "Collects funding rates from crypto exchanges", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the collector continuously
    Run {
        /// Collection interval in seconds
        #[arg(short, long, default_value_t = 60)]
        interval: u64,
    },
    /// Collect data once and exit
    Once,
    /// Run database migrations
    Migrate,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    info!("Starting Funding Rate Collector");
    
    // Load environment variables
    dotenvy::dotenv().ok();
    
    // Parse command line arguments
    let cli = Cli::parse();
    
    // Get database URL
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres123@localhost:5432/funding_arbitrage".to_string());
    
    info!("Connecting to database...");
    
    // Create database connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    
    info!("Connected to database successfully");
    
    // Run migrations
    info!("Running database migrations...");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;
    info!("Migrations completed successfully");
    
    match cli.command {
        Some(Commands::Run { interval }) => {
            info!("Starting collector with {}s interval", interval);
            let collector = DataCollector::new(pool, interval).await?;
            collector.run().await?;
        }
        Some(Commands::Once) => {
            info!("Running single collection cycle");
            let collector = DataCollector::new(pool, 60).await?;
            collector.run_once().await?;
        }
        Some(Commands::Migrate) => {
            info!("Migrations already completed");
        }
        None => {
            // Default: run continuously with 60s interval
            info!("No command specified, running collector with 60s interval");
            let collector = DataCollector::new(pool, 60).await?;
            collector.run().await?;
        }
    }
    
    Ok(())
}