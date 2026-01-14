# Quick Start Guide

## 🚀 Get Started in 5 Minutes

### Prerequisites
- Rust 1.70+ ([Install](https://rustup.rs/))
- Git

### Step 1: Clone Hyperliquid SDK

```bash
# In your workspace directory
git clone https://github.com/hyperliquid-dex/hyperliquid-rust-sdk.git
cd crypto-lob-collector
```

### Step 2: Update SDK Path

Edit `Cargo.toml` line 9:
```toml
hyperliquid_rust_sdk = { path = "../hyperliquid_rust_sdk" }
```

Make sure it points to where you cloned the SDK.

### Step 3: Build

```bash
cargo build --release
```

This will take a few minutes the first time.

### Step 4: Run!

```bash
# Collect BTC LOB and trades on mainnet
cargo run --release --bin collect_all BTC ./data
```

You'll see output like:
```
INFO  Starting combined LOB and trade collector:
INFO    Symbol: BTC
INFO    Buffer capacity: 10000
INFO  Subscribed to L2 book for BTC (ID: 1)
INFO  Subscribed to trades for BTC (ID: 2)
INFO  Collected 1000 LOB snapshots
INFO  Collected 1000 trades
```

Press `Ctrl+C` to stop.

### Step 5: Analyze Data

```bash
# Install Python dependencies
pip install pandas pyarrow numpy matplotlib

# Run analysis
python examples/analyze_data.py
```

## 📊 What You Get

After running for a few minutes, you'll have:

```
data/
├── lob_snapshots/
│   └── BTC_2025-01-08.parquet    # Order book snapshots
└── trades/
    └── BTC_trades_2025-01-08.parquet  # Individual trades
```

## 🎯 Common Use Cases

### High-Frequency LOB Analysis
```bash
cargo run --release --bin collect_lob BTC ./data 5000 5 mainnet
```
- Small buffer (5000)
- Fast flush (5 seconds)
- Mainnet data

### Long-Running Collection
```bash
nohup cargo run --release --bin collect_all BTC ./data 50000 30 mainnet > collector.log 2>&1 &
```
- Runs in background
- Large buffer (50000)
- Saves to log file

### Test with Testnet
```bash
cargo run --release --bin collect_all ETH ./data 1000 5 testnet
```
- Uses testnet (free, no real trades)
- Fast flush for testing

## 📈 Quick Python Analysis

```python
import pandas as pd

# Load data
df = pd.read_parquet('data/lob_snapshots/BTC_2025-01-08.parquet')

# Convert timestamp
df['time'] = pd.to_datetime(df['timestamp_us'], unit='us')

# Extract best prices
df['best_bid'] = df['bid_prices'].apply(lambda x: x[0])
df['best_ask'] = df['ask_prices'].apply(lambda x: x[0])
df['mid'] = (df['best_bid'] + df['best_ask']) / 2

# Plot
import matplotlib.pyplot as plt
plt.plot(df['time'], df['mid'])
plt.title('BTC Mid Price')
plt.show()
```

## 🔧 Troubleshooting

### "hyperliquid_rust_sdk not found"
- Check SDK path in `Cargo.toml`
- Make sure SDK is cloned
- Try: `cargo clean && cargo build --release`

### WebSocket fails
- Check internet connection
- Try testnet: `... testnet`
- Check symbol exists

### Out of disk space
- Check: `df -h`
- Delete old `.parquet` files
- Use compression (already enabled)

## 📚 Next Steps

1. Read `README.md` for detailed documentation
2. Check `PROJECT_SUMMARY.md` for architecture
3. See `examples/analyze_data.py` for analysis
4. Modify processors for custom features

## 💡 Tips

- **Start small**: Test with 1-5 minutes of data first
- **Monitor resources**: Use `htop` to check CPU/memory
- **Compress old data**: `gzip data/**/*.parquet` for archival
- **Different symbols**: Try ETH, SOL, AVAX, etc.

## ⚡ Performance Tuning

| Scenario | Buffer | Flush | Notes |
|----------|--------|-------|-------|
| Testing | 1,000 | 5s | Fast feedback |
| Research | 10,000 | 10s | Balanced |
| Production | 50,000 | 30s | Max throughput |

## 🎓 For Researchers

This codebase supports:
- **LOB Dynamics**: 100ms snapshots, 40 depth levels
- **OFI Analysis**: Tick-by-tick with BUY/SELL
- **Models**: DeepLOB, LSTM, Hawkes processes
- **Analysis**: pandas, polars, R arrow

See research papers in `uploads/` directory.

---

**Happy collecting! 📊🚀**
