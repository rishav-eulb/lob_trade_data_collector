use crate::storage::LOBParquetWriter;
use crate::types::{CollectorError, LOBSnapshot, Level, Result};
use chrono::Utc;
use hyperliquid_rust_sdk::{BaseUrl, InfoClient, Message, Subscription};
use log::{error, info, warn};
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc::unbounded_channel;
use tokio::time::interval;

pub struct HyperliquidLOBCollector {
    symbol: String,
    output_dir: PathBuf,
    buffer_capacity: usize,
    flush_interval_secs: u64,
    base_url: BaseUrl,
}

impl HyperliquidLOBCollector {
    pub fn new(
        symbol: String,
        output_dir: PathBuf,
        buffer_capacity: usize,
        flush_interval_secs: u64,
        base_url: BaseUrl,
    ) -> Self {
        Self {
            symbol,
            output_dir,
            buffer_capacity,
            flush_interval_secs,
            base_url,
        }
    }

    /// Start collecting LOB snapshots
    pub async fn start(&self) -> Result<()> {
        info!(
            "Starting LOB collector for {} with buffer capacity {}",
            self.symbol, self.buffer_capacity
        );

        // Create InfoClient for WebSocket connection with reconnection enabled
        let mut info_client = InfoClient::with_reconnect(None, Some(self.base_url))
            .await
            .map_err(|e| CollectorError::HyperliquidSdk(e.to_string()))?;

        // Set up channel for receiving LOB updates
        let (sender, mut receiver) = unbounded_channel();

        // Subscribe to L2 book data
        let subscription_id = info_client
            .subscribe(
                Subscription::L2Book {
                    coin: self.symbol.clone(),
                },
                sender,
            )
            .await
            .map_err(|e| CollectorError::HyperliquidSdk(e.to_string()))?;

        info!("Subscribed to L2 book for {} (ID: {})", self.symbol, subscription_id);

        // Generate output file path
        let date_str = Utc::now().format("%Y-%m-%d").to_string();
        let output_path = self
            .output_dir
            .join(format!("{}_{}.parquet", self.symbol, date_str));

        let mut writer = LOBParquetWriter::new(
            output_path.to_string_lossy().to_string(),
            self.buffer_capacity,
        );

        // Set up periodic flush timer
        let mut flush_timer = interval(Duration::from_secs(self.flush_interval_secs));

        let mut record_count = 0u64;

        loop {
            tokio::select! {
                // Handle incoming LOB updates
                msg = receiver.recv() => {
                    if let Some(message) = msg {
                        match message {
                            Message::L2Book(l2_book) => {
                                match self.process_l2_book(&l2_book, &mut writer).await {
                                    Ok(_) => {
                                        record_count += 1;
                                        if record_count % 1000 == 0 {
                                            info!("Collected {} LOB snapshots", record_count);
                                        }
                                    }
                                    Err(e) => {
                                        error!("Error processing L2 book: {}", e);
                                    }
                                }
                            }
                            Message::NoData => {
                                warn!("WebSocket disconnected");
                            }
                            _ => {
                                // Ignore other message types
                            }
                        }
                    } else {
                        warn!("Channel closed, stopping collector");
                        break;
                    }
                }

                // Periodic flush
                _ = flush_timer.tick() => {
                    if writer.buffer_size() > 0 {
                        match writer.flush().await {
                            Ok(count) => {
                                info!("Periodic flush: wrote {} snapshots", count);
                            }
                            Err(e) => {
                                error!("Error flushing buffer: {}", e);
                            }
                        }
                    }
                }
            }

            // Flush if buffer is full
            if writer.should_flush() {
                match writer.flush().await {
                    Ok(count) => {
                        info!("Buffer full flush: wrote {} snapshots", count);
                    }
                    Err(e) => {
                        error!("Error flushing buffer: {}", e);
                    }
                }
            }
        }

        // Final flush
        if writer.buffer_size() > 0 {
            writer.flush().await?;
        }

        // Unsubscribe
        info_client
            .unsubscribe(subscription_id)
            .await
            .map_err(|e| CollectorError::HyperliquidSdk(e.to_string()))?;

        info!("LOB collector stopped. Total snapshots: {}", record_count);
        Ok(())
    }

    /// Process L2 book message and add to writer
    async fn process_l2_book(
        &self,
        l2_book: &hyperliquid_rust_sdk::L2Book,
        writer: &mut LOBParquetWriter,
    ) -> Result<()> {
        let timestamp = Utc::now();

        // Extract bids and asks
        let mut bids = Vec::new();
        let mut asks = Vec::new();

        if l2_book.data.levels.len() >= 2 {
            // Bids are in levels[0]
            for bid in &l2_book.data.levels[0] {
                let price = bid
                    .px
                    .parse::<f64>()
                    .map_err(|e| CollectorError::InvalidData(e.to_string()))?;
                let quantity = bid
                    .sz
                    .parse::<f64>()
                    .map_err(|e| CollectorError::InvalidData(e.to_string()))?;
                bids.push(Level { price, quantity });
            }

            // Asks are in levels[1]
            for ask in &l2_book.data.levels[1] {
                let price = ask
                    .px
                    .parse::<f64>()
                    .map_err(|e| CollectorError::InvalidData(e.to_string()))?;
                let quantity = ask
                    .sz
                    .parse::<f64>()
                    .map_err(|e| CollectorError::InvalidData(e.to_string()))?;
                asks.push(Level { price, quantity });
            }
        }

        let snapshot = LOBSnapshot::new(self.symbol.clone(), timestamp, bids, asks);

        writer.add_snapshot(snapshot)?;

        Ok(())
    }
}
