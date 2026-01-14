use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Trade side classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeSide {
    Buy,
    Sell,
}

impl TradeSide {
    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "B" | "BUY" => TradeSide::Buy,
            "A" | "S" | "SELL" => TradeSide::Sell,
            _ => TradeSide::Buy, // Default
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            TradeSide::Buy => "BUY".to_string(),
            TradeSide::Sell => "SELL".to_string(),
        }
    }
}

/// Individual trade record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    /// Timestamp in microseconds since epoch
    pub timestamp_us: i64,
    
    /// Symbol (e.g., "BTC", "ETH")
    pub symbol: String,
    
    /// Trade price
    pub price: f64,
    
    /// Trade quantity
    pub quantity: f64,
    
    /// Trade side (Buy or Sell from taker perspective)
    pub side: TradeSide,
    
    /// Trade ID
    pub trade_id: u64,
    
    /// Transaction hash (optional)
    pub hash: Option<String>,
}

impl Trade {
    pub fn new(
        timestamp: DateTime<Utc>,
        symbol: String,
        price: f64,
        quantity: f64,
        side: TradeSide,
        trade_id: u64,
        hash: Option<String>,
    ) -> Self {
        Self {
            timestamp_us: timestamp.timestamp_micros(),
            symbol,
            price,
            quantity,
            side,
            trade_id,
            hash,
        }
    }

    /// Calculate trade value (price * quantity)
    pub fn value(&self) -> f64 {
        self.price * self.quantity
    }
}

/// Order Flow Imbalance metrics over a time window
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OFIMetrics {
    /// Window start timestamp (microseconds)
    pub window_start_us: i64,
    
    /// Window end timestamp (microseconds)
    pub window_end_us: i64,
    
    /// Symbol
    pub symbol: String,
    
    /// Number of buy trades
    pub buy_count: u32,
    
    /// Number of sell trades
    pub sell_count: u32,
    
    /// Total buy volume
    pub buy_volume: f64,
    
    /// Total sell volume
    pub sell_volume: f64,
    
    /// Order Flow Imbalance (buy_volume - sell_volume)
    pub ofi: f64,
}

impl OFIMetrics {
    pub fn new(
        window_start: DateTime<Utc>,
        window_end: DateTime<Utc>,
        symbol: String,
    ) -> Self {
        Self {
            window_start_us: window_start.timestamp_micros(),
            window_end_us: window_end.timestamp_micros(),
            symbol,
            buy_count: 0,
            sell_count: 0,
            buy_volume: 0.0,
            sell_volume: 0.0,
            ofi: 0.0,
        }
    }

    pub fn add_trade(&mut self, trade: &Trade) {
        match trade.side {
            TradeSide::Buy => {
                self.buy_count += 1;
                self.buy_volume += trade.quantity;
            }
            TradeSide::Sell => {
                self.sell_count += 1;
                self.sell_volume += trade.quantity;
            }
        }
        self.ofi = self.buy_volume - self.sell_volume;
    }
}
