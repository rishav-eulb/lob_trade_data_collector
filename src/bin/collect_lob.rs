use crypto_lob_collector::HyperliquidLOBCollector;
use hyperliquid_rust_sdk::BaseUrl;
use std::env;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logger
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();

    // Parse command line arguments
    let args: Vec<String> = env::args().collect();

    let symbol = if args.len() > 1 {
        args[1].clone()
    } else {
        "BTC".to_string()
    };

    let output_dir = if args.len() > 2 {
        PathBuf::from(&args[2])
    } else {
        PathBuf::from("./data/lob_snapshots")
    };

    let buffer_capacity: usize = if args.len() > 3 {
        args[3].parse().unwrap_or(10000)
    } else {
        10000
    };

    let flush_interval: u64 = if args.len() > 4 {
        args[4].parse().unwrap_or(10)
    } else {
        10
    };

    let use_mainnet = if args.len() > 5 {
        args[5].to_lowercase() == "mainnet"
    } else {
        true
    };

    let base_url = if use_mainnet {
        BaseUrl::Mainnet
    } else {
        BaseUrl::Testnet
    };

    log::info!("Starting LOB collector:");
    log::info!("  Symbol: {}", symbol);
    log::info!("  Output directory: {}", output_dir.display());
    log::info!("  Buffer capacity: {}", buffer_capacity);
    log::info!("  Flush interval: {} seconds", flush_interval);
    log::info!("  Network: {}", if use_mainnet { "Mainnet" } else { "Testnet" });

    // Create collector
    let collector = HyperliquidLOBCollector::new(
        symbol,
        output_dir,
        buffer_capacity,
        flush_interval,
        base_url,
    );

    // Start collection
    collector.start().await?;

    Ok(())
}
