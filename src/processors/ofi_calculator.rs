use crate::types::{OFIMetrics, Trade};
use chrono::{DateTime, Duration, Utc};
use std::collections::VecDeque;

/// Calculator for Order Flow Imbalance metrics
pub struct OFICalculator {
    window_duration: Duration,
    trade_buffer: VecDeque<Trade>,
}

impl OFICalculator {
    pub fn new(window_duration_ms: i64) -> Self {
        Self {
            window_duration: Duration::milliseconds(window_duration_ms),
            trade_buffer: VecDeque::new(),
        }
    }

    /// Add a trade to the buffer
    pub fn add_trade(&mut self, trade: Trade) {
        self.trade_buffer.push_back(trade);
        self.cleanup_old_trades();
    }

    /// Calculate OFI metrics for the current window
    pub fn calculate_ofi(&self, symbol: &str) -> Option<OFIMetrics> {
        if self.trade_buffer.is_empty() {
            return None;
        }

        let now = Utc::now();
        let window_start = now - self.window_duration;

        let mut metrics = OFIMetrics::new(window_start, now, symbol.to_string());

        for trade in &self.trade_buffer {
            let trade_time = DateTime::from_timestamp_micros(trade.timestamp_us)?;
            if trade_time >= window_start && trade_time <= now {
                metrics.add_trade(trade);
            }
        }

        Some(metrics)
    }

    /// Get all OFI metrics for non-overlapping windows
    pub fn calculate_all_windows(
        &self,
        symbol: &str,
        num_windows: usize,
    ) -> Vec<OFIMetrics> {
        let mut results = Vec::new();

        if self.trade_buffer.is_empty() {
            return results;
        }

        let now = Utc::now();

        for i in 0..num_windows {
            let window_end = now - (self.window_duration * i as i32);
            let window_start = window_end - self.window_duration;

            let mut metrics = OFIMetrics::new(window_start, window_end, symbol.to_string());

            for trade in &self.trade_buffer {
                if let Some(trade_time) = DateTime::from_timestamp_micros(trade.timestamp_us) {
                    if trade_time >= window_start && trade_time < window_end {
                        metrics.add_trade(trade);
                    }
                }
            }

            results.push(metrics);
        }

        results
    }

    /// Remove trades older than the window
    fn cleanup_old_trades(&mut self) {
        let cutoff = Utc::now() - self.window_duration;
        let cutoff_micros = cutoff.timestamp_micros();

        while let Some(trade) = self.trade_buffer.front() {
            if trade.timestamp_us < cutoff_micros {
                self.trade_buffer.pop_front();
            } else {
                break;
            }
        }
    }

    /// Get the number of trades in the buffer
    pub fn buffer_size(&self) -> usize {
        self.trade_buffer.len()
    }

    /// Clear the trade buffer
    pub fn clear(&mut self) {
        self.trade_buffer.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::TradeSide;

    #[test]
    fn test_ofi_calculation() {
        let mut calculator = OFICalculator::new(1000); // 1 second window

        let now = Utc::now();

        // Add buy trades
        for i in 0..5 {
            let trade = Trade::new(
                now - Duration::milliseconds(i * 100),
                "BTC".to_string(),
                50000.0 + i as f64,
                1.0,
                TradeSide::Buy,
                i as u64,
                None,
            );
            calculator.add_trade(trade);
        }

        // Add sell trades
        for i in 0..3 {
            let trade = Trade::new(
                now - Duration::milliseconds(i * 100),
                "BTC".to_string(),
                50000.0 - i as f64,
                1.0,
                TradeSide::Sell,
                (i + 5) as u64,
                None,
            );
            calculator.add_trade(trade);
        }

        let ofi = calculator.calculate_ofi("BTC").unwrap();
        assert_eq!(ofi.buy_count, 5);
        assert_eq!(ofi.sell_count, 3);
        assert_eq!(ofi.buy_volume, 5.0);
        assert_eq!(ofi.sell_volume, 3.0);
        assert_eq!(ofi.ofi, 2.0);
    }
}
