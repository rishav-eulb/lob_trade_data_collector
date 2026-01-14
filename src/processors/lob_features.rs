use crate::types::LOBSnapshot;

/// Extract features from LOB snapshots for analysis
pub struct LOBFeaturesProcessor;

impl LOBFeaturesProcessor {
    pub fn new() -> Self {
        Self
    }

    /// Calculate weighted mid price
    pub fn weighted_mid_price(&self, snapshot: &LOBSnapshot) -> Option<f64> {
        if snapshot.bids.is_empty() || snapshot.asks.is_empty() {
            return None;
        }

        let best_bid = &snapshot.bids[0];
        let best_ask = &snapshot.asks[0];

        let total_qty = best_bid.quantity + best_ask.quantity;
        if total_qty == 0.0 {
            return None;
        }

        Some(
            (best_bid.price * best_ask.quantity + best_ask.price * best_bid.quantity) / total_qty,
        )
    }

    /// Calculate Volume-Weighted Average Price (VWAP) at depth
    pub fn vwap(&self, snapshot: &LOBSnapshot, depth: usize, is_bid: bool) -> Option<f64> {
        let levels = if is_bid {
            &snapshot.bids
        } else {
            &snapshot.asks
        };

        if levels.is_empty() {
            return None;
        }

        let mut total_value = 0.0;
        let mut total_volume = 0.0;

        for level in levels.iter().take(depth) {
            total_value += level.price * level.quantity;
            total_volume += level.quantity;
        }

        if total_volume == 0.0 {
            None
        } else {
            Some(total_value / total_volume)
        }
    }

    /// Calculate order imbalance at multiple depths
    pub fn multi_depth_imbalance(&self, snapshot: &LOBSnapshot, depths: &[usize]) -> Vec<f64> {
        depths
            .iter()
            .map(|&depth| snapshot.order_imbalance(depth).unwrap_or(0.0))
            .collect()
    }

    /// Calculate bid-ask spread in basis points
    pub fn spread_bps(&self, snapshot: &LOBSnapshot) -> Option<f64> {
        if snapshot.bids.is_empty() || snapshot.asks.is_empty() {
            return None;
        }

        let mid_price = snapshot.mid_price()?;
        let spread = snapshot.spread()?;

        Some((spread / mid_price) * 10000.0)
    }

    /// Calculate depth-weighted price impact
    pub fn price_impact(&self, snapshot: &LOBSnapshot, volume: f64, is_buy: bool) -> Option<f64> {
        let levels = if is_buy {
            &snapshot.asks
        } else {
            &snapshot.bids
        };

        if levels.is_empty() {
            return None;
        }

        let mut remaining = volume;
        let mut total_cost = 0.0;

        for level in levels {
            let fill_qty = remaining.min(level.quantity);
            total_cost += fill_qty * level.price;
            remaining -= fill_qty;

            if remaining <= 0.0 {
                break;
            }
        }

        if remaining > 0.0 {
            // Not enough liquidity
            return None;
        }

        let avg_price = total_cost / volume;
        let reference_price = levels[0].price;

        Some(((avg_price - reference_price) / reference_price).abs() * 10000.0)
    }
}

impl Default for LOBFeaturesProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Level;
    use chrono::Utc;

    fn create_test_snapshot() -> LOBSnapshot {
        let bids = vec![
            Level {
                price: 100.0,
                quantity: 10.0,
            },
            Level {
                price: 99.5,
                quantity: 20.0,
            },
            Level {
                price: 99.0,
                quantity: 30.0,
            },
        ];

        let asks = vec![
            Level {
                price: 100.5,
                quantity: 15.0,
            },
            Level {
                price: 101.0,
                quantity: 25.0,
            },
            Level {
                price: 101.5,
                quantity: 35.0,
            },
        ];

        LOBSnapshot::new("BTC".to_string(), Utc::now(), bids, asks)
    }

    #[test]
    fn test_weighted_mid_price() {
        let snapshot = create_test_snapshot();
        let processor = LOBFeaturesProcessor::new();

        let wmp = processor.weighted_mid_price(&snapshot).unwrap();
        assert!(wmp > 100.0 && wmp < 100.5);
    }

    #[test]
    fn test_spread_bps() {
        let snapshot = create_test_snapshot();
        let processor = LOBFeaturesProcessor::new();

        let spread_bps = processor.spread_bps(&snapshot).unwrap();
        assert!(spread_bps > 0.0);
    }
}
