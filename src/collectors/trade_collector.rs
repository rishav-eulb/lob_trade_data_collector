use crate::storage::TradeParquetWriter;
use crate::types::{CollectorError, Result, Trade, TradeSide};
use chrono::{DateTime, Utc};
use hyperliquid_rust_sdk::{BaseUrl, InfoClient, Message, Subscription};
use log::{error, info, warn};
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc::unbounded_channel;
use tokio::time::interval;

pub struct HyperliquidTradeCollector {
    symbol: String,
    output_dir: PathBuf,
    buffer_capacity: usize,
    flush_interval_secs: u64,
    base_url: BaseUrl,
}

impl HyperliquidTradeCollector {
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

    /// Start collecting trades
    pub async fn start(&self) -> Result<()> {
        info!(
            "Starting trade collector for {} with buffer capacity {}",
            self.symbol, self.buffer_capacity
        );

        // Create InfoClient for WebSocket connection with reconnection enabled
        let mut info_client = InfoClient::with_reconnect(None, Some(self.base_url))
            .await
            .map_err(|e| CollectorError::HyperliquidSdk(e.to_string()))?;

        // Set up channel for receiving trade updates
        let (sender, mut receiver) = unbounded_channel();

        // Subscribe to trades
        let subscription_id = info_client
            .subscribe(
                Subscription::Trades {
                    coin: self.symbol.clone(),
                },
                sender,
            )
            .await
            .map_err(|e| CollectorError::HyperliquidSdk(e.to_string()))?;

        info!("Subscribed to trades for {} (ID: {})", self.symbol, subscription_id);

        // Generate output file path
        let date_str = Utc::now().format("%Y-%m-%d").to_string();
        let output_path = self
            .output_dir
            .join(format!("{}_trades_{}.parquet", self.symbol, date_str));

        let mut writer = TradeParquetWriter::new(
            output_path.to_string_lossy().to_string(),
            self.buffer_capacity,
        );

        // Set up periodic flush timer
        let mut flush_timer = interval(Duration::from_secs(self.flush_interval_secs));

        let mut record_count = 0u64;

        loop {
            tokio::select! {
                // Handle incoming trade updates
                msg = receiver.recv() => {
                    if let Some(message) = msg {
                        match message {
                            Message::Trades(trades) => {
                                for trade_data in &trades.data {
                                    match self.process_trade(trade_data, &mut writer).await {
                                        Ok(_) => {
                                            record_count += 1;
                                            if record_count % 1000 == 0 {
                                                info!("Collected {} trades", record_count);
                                            }
                                        }
                                        Err(e) => {
                                            error!("Error processing trade: {}", e);
                                        }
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
                                info!("Periodic flush: wrote {} trades", count);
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
                        info!("Buffer full flush: wrote {} trades", count);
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

        info!("Trade collector stopped. Total trades: {}", record_count);
        Ok(())
    }

    /// Process trade message and add to writer
    async fn process_trade(
        &self,
        trade_data: &hyperliquid_rust_sdk::Trade,
        writer: &mut TradeParquetWriter,
    ) -> Result<()> {
        // Convert timestamp from milliseconds to DateTime
        let timestamp = DateTime::from_timestamp_millis(trade_data.time as i64)
            .ok_or_else(|| CollectorError::InvalidData("Invalid timestamp".to_string()))?;

        let price = trade_data
            .px
            .parse::<f64>()
            .map_err(|e| CollectorError::InvalidData(e.to_string()))?;

        let quantity = trade_data
            .sz
            .parse::<f64>()
            .map_err(|e| CollectorError::InvalidData(e.to_string()))?;

        let side = TradeSide::from_str(&trade_data.side);

        let trade = Trade::new(
            timestamp,
            trade_data.coin.clone(),
            price,
            quantity,
            side,
            trade_data.tid,
            Some(trade_data.hash.clone()),
        );

        writer.add_trade(trade)?;

        Ok(())
    }
}
