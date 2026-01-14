use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Level in the order book (price, quantity)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Level {
    pub price: f64,
    pub quantity: f64,
}

/// Limit Order Book snapshot at a specific timestamp
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LOBSnapshot {
    /// Timestamp in microseconds since epoch
    pub timestamp_us: i64,
    
    /// Symbol (e.g., "BTC", "ETH")
    pub symbol: String,
    
    /// Bid levels (sorted best to worst)
    pub bids: Vec<Level>,
    
    /// Ask levels (sorted best to worst)
    pub asks: Vec<Level>,
    
    /// Number of bid levels
    pub bid_count: u32,
    
    /// Number of ask levels
    pub ask_count: u32,
}

impl LOBSnapshot {
    pub fn new(symbol: String, timestamp: DateTime<Utc>, bids: Vec<Level>, asks: Vec<Level>) -> Self {
        let bid_count = bids.len() as u32;
        let ask_count = asks.len() as u32;
        
        Self {
            timestamp_us: timestamp.timestamp_micros(),
            symbol,
            bids,
            asks,
            bid_count,
            ask_count,
        }
    }

    /// Calculate mid price
    pub fn mid_price(&self) -> Option<f64> {
        if self.bids.is_empty() || self.asks.is_empty() {
            return None;
        }
        Some((self.bids[0].price + self.asks[0].price) / 2.0)
    }

    /// Calculate spread
    pub fn spread(&self) -> Option<f64> {
        if self.bids.is_empty() || self.asks.is_empty() {
            return None;
        }
        Some(self.asks[0].price - self.bids[0].price)
    }

    /// Calculate order imbalance at a given depth
    pub fn order_imbalance(&self, depth: usize) -> Option<f64> {
        let bid_volume: f64 = self.bids.iter().take(depth).map(|l| l.quantity).sum();
        let ask_volume: f64 = self.asks.iter().take(depth).map(|l| l.quantity).sum();
        
        if bid_volume + ask_volume == 0.0 {
            return None;
        }
        
        Some((bid_volume - ask_volume) / (bid_volume + ask_volume))
    }
}
