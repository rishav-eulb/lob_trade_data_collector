# Setup Instructions

## Step 1: Install Hyperliquid Rust SDK

The project depends on the Hyperliquid Rust SDK. You need to set it up as follows:

### Option 1: From GitHub (Recommended)

```bash
# Clone the Hyperliquid SDK
cd /path/to/your/workspace
git clone https://github.com/hyperliquid-dex/hyperliquid-rust-sdk.git

# Update the Cargo.toml path
# Edit crypto-lob-collector/Cargo.toml and update:
# hyperliquid_rust_sdk = { path = "../hyperliquid_rust_sdk" }
# to point to your local copy
```

### Option 2: Use crates.io (when available)

```toml
[dependencies]
hyperliquid_rust_sdk = "0.6"
```

## Step 2: Build the Project

```bash
cd crypto-lob-collector
cargo build --release
```

## Step 3: Create Data Directories

```bash
mkdir -p data/lob_snapshots
mkdir -p data/trades
```

## Step 4: Run Collectors

### For LOB Data
```bash
cargo run --release --bin collect_lob BTC ./data/lob_snapshots 10000 10 mainnet
```

### For Trade Data
```bash
cargo run --release --bin collect_trades BTC ./data/trades 10000 10 mainnet
```

### For Both (Recommended)
```bash
cargo run --release --bin collect_all BTC ./data 10000 10 mainnet
```

## Troubleshooting

### SDK Not Found

If you see an error about `hyperliquid_rust_sdk` not being found, ensure:

1. The SDK is cloned in the correct location
2. The path in `Cargo.toml` points to the SDK directory
3. Run `cargo clean` and `cargo build` again

### Network Issues

If WebSocket connections fail:
- Check your internet connection
- Try testnet instead: `... testnet` instead of `mainnet`
- Verify Hyperliquid API is accessible

## Python Analysis Setup

To run the example analysis script:

```bash
# Install dependencies
pip install pandas numpy matplotlib pyarrow

# Run analysis
python examples/analyze_data.py
```

## Supported Symbols

Common symbols on Hyperliquid:
- BTC (Bitcoin)
- ETH (Ethereum)
- SOL (Solana)
- AVAX (Avalanche)
- And many more...

Check https://app.hyperliquid.xyz/ for available symbols.
