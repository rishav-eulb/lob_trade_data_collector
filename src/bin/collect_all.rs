use crypto_lob_collector::{HyperliquidLOBCollector, HyperliquidTradeCollector};
use hyperliquid_rust_sdk::BaseUrl;
use std::env;
use std::path::PathBuf;
use tokio::task;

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
        PathBuf::from("./data")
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

    log::info!("Starting combined LOB and trade collector:");
    log::info!("  Symbol: {}", symbol);
    log::info!("  Output directory: {}", output_dir.display());
    log::info!("  Buffer capacity: {}", buffer_capacity);
    log::info!("  Flush interval: {} seconds", flush_interval);
    log::info!("  Network: {}", if use_mainnet { "Mainnet" } else { "Testnet" });

    let lob_output_dir = output_dir.join("lob_snapshots");
    let trade_output_dir = output_dir.join("trades");

    // Create collectors
    let lob_symbol = symbol.clone();
    let trade_symbol = symbol.clone();

    let lob_collector = HyperliquidLOBCollector::new(
        lob_symbol,
        lob_output_dir,
        buffer_capacity,
        flush_interval,
        base_url,
    );

    let trade_collector = HyperliquidTradeCollector::new(
        trade_symbol,
        trade_output_dir,
        buffer_capacity,
        flush_interval,
        base_url,
    );

    // Spawn both collectors
    let lob_handle = task::spawn(async move {
        if let Err(e) = lob_collector.start().await {
            log::error!("LOB collector error: {}", e);
        }
    });

    let trade_handle = task::spawn(async move {
        if let Err(e) = trade_collector.start().await {
            log::error!("Trade collector error: {}", e);
        }
    });

    // Wait for both to complete (or Ctrl+C)
    tokio::select! {
        _ = lob_handle => {
            log::info!("LOB collector finished");
        }
        _ = trade_handle => {
            log::info!("Trade collector finished");
        }
        _ = tokio::signal::ctrl_c() => {
            log::info!("Received Ctrl+C, shutting down...");
        }
    }

    Ok(())
}
