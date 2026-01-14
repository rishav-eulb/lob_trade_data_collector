#!/usr/bin/env python3
"""
Example analysis script for collected LOB and trade data
Demonstrates how to load and analyze Parquet files with pandas
"""

import pandas as pd
import numpy as np
import matplotlib.pyplot as plt
from pathlib import Path

def load_lob_data(filepath):
    """Load LOB snapshot data from Parquet file"""
    df = pd.read_parquet(filepath)
    
    # Convert timestamp to datetime
    df['timestamp'] = pd.to_datetime(df['timestamp_us'], unit='us')
    
    # Extract best bid/ask
    df['best_bid'] = df['bid_prices'].apply(lambda x: x[0] if len(x) > 0 else np.nan)
    df['best_ask'] = df['ask_prices'].apply(lambda x: x[0] if len(x) > 0 else np.nan)
    df['best_bid_qty'] = df['bid_quantities'].apply(lambda x: x[0] if len(x) > 0 else np.nan)
    df['best_ask_qty'] = df['ask_quantities'].apply(lambda x: x[0] if len(x) > 0 else np.nan)
    
    # Calculate features
    df['mid_price'] = (df['best_bid'] + df['best_ask']) / 2
    df['spread'] = df['best_ask'] - df['best_bid']
    df['spread_bps'] = (df['spread'] / df['mid_price']) * 10000
    
    return df

def calculate_order_imbalance(df, depth=1):
    """Calculate order imbalance at given depth"""
    def get_imbalance(row, depth):
        bid_vol = sum(row['bid_quantities'][:depth])
        ask_vol = sum(row['ask_quantities'][:depth])
        if bid_vol + ask_vol == 0:
            return 0
        return (bid_vol - ask_vol) / (bid_vol + ask_vol)
    
    df[f'imbalance_{depth}'] = df.apply(lambda row: get_imbalance(row, depth), axis=1)
    return df

def load_trade_data(filepath):
    """Load trade data from Parquet file"""
    df = pd.read_parquet(filepath)
    
    # Convert timestamp to datetime
    df['timestamp'] = pd.to_datetime(df['timestamp_us'], unit='us')
    
    # Calculate trade value
    df['value'] = df['price'] * df['quantity']
    
    return df

def calculate_ofi(trades_df, window='1S'):
    """Calculate Order Flow Imbalance over rolling window"""
    # Separate buy and sell trades
    trades_df['buy_volume'] = trades_df.apply(
        lambda x: x['quantity'] if x['side'] == 'BUY' else 0, axis=1
    )
    trades_df['sell_volume'] = trades_df.apply(
        lambda x: x['quantity'] if x['side'] == 'SELL' else 0, axis=1
    )
    
    # Resample to window
    ofi_df = trades_df.set_index('timestamp').resample(window).agg({
        'buy_volume': 'sum',
        'sell_volume': 'sum',
        'price': 'last'
    })
    
    # Calculate OFI
    ofi_df['ofi'] = ofi_df['buy_volume'] - ofi_df['sell_volume']
    ofi_df['ofi_normalized'] = ofi_df['ofi'] / (ofi_df['buy_volume'] + ofi_df['sell_volume'])
    
    return ofi_df

def plot_lob_analysis(df, symbol='BTC', output_path='lob_analysis.png'):
    """Create visualization of LOB analysis"""
    fig, axes = plt.subplots(3, 1, figsize=(14, 10))
    
    # Plot mid price
    axes[0].plot(df['timestamp'], df['mid_price'], linewidth=0.5)
    axes[0].set_title(f'{symbol} Mid Price')
    axes[0].set_ylabel('Price')
    axes[0].grid(True, alpha=0.3)
    
    # Plot spread
    axes[1].plot(df['timestamp'], df['spread_bps'], linewidth=0.5, color='orange')
    axes[1].set_title(f'{symbol} Spread (bps)')
    axes[1].set_ylabel('Spread (bps)')
    axes[1].grid(True, alpha=0.3)
    
    # Plot order imbalance
    if 'imbalance_1' in df.columns:
        axes[2].plot(df['timestamp'], df['imbalance_1'], linewidth=0.5, color='green')
        axes[2].axhline(y=0, color='red', linestyle='--', alpha=0.5)
        axes[2].set_title(f'{symbol} Order Imbalance (Level 1)')
        axes[2].set_ylabel('Imbalance')
        axes[2].grid(True, alpha=0.3)
    
    axes[2].set_xlabel('Time')
    plt.tight_layout()
    plt.savefig(output_path, dpi=150)
    print(f"Saved plot to {output_path}")

def plot_trade_analysis(trades_df, symbol='BTC', output_path='trade_analysis.png'):
    """Create visualization of trade analysis"""
    fig, axes = plt.subplots(2, 1, figsize=(14, 8))
    
    # Plot price with buy/sell markers
    buy_trades = trades_df[trades_df['side'] == 'BUY']
    sell_trades = trades_df[trades_df['side'] == 'SELL']
    
    axes[0].scatter(buy_trades['timestamp'], buy_trades['price'], 
                    c='green', alpha=0.5, s=10, label='Buy')
    axes[0].scatter(sell_trades['timestamp'], sell_trades['price'], 
                    c='red', alpha=0.5, s=10, label='Sell')
    axes[0].set_title(f'{symbol} Trades')
    axes[0].set_ylabel('Price')
    axes[0].legend()
    axes[0].grid(True, alpha=0.3)
    
    # Plot trade volume
    axes[1].scatter(trades_df['timestamp'], trades_df['quantity'], 
                    c='blue', alpha=0.5, s=10)
    axes[1].set_title(f'{symbol} Trade Volume')
    axes[1].set_ylabel('Quantity')
    axes[1].set_xlabel('Time')
    axes[1].grid(True, alpha=0.3)
    
    plt.tight_layout()
    plt.savefig(output_path, dpi=150)
    print(f"Saved plot to {output_path}")

def main():
    """Main analysis pipeline"""
    print("Loading data...")
    
    # Example file paths (adjust as needed)
    lob_file = Path('/Users/rj39/Desktop/hyperliquid_data_collector/crypto-lob-collector/data/lob_snapshots/BTC_2026-01-09.parquet')
    trade_file = Path('/Users/rj39/Desktop/hyperliquid_data_collector/crypto-lob-collector/data/trades/BTC_trades_2026-01-09.parquet')
    
    if lob_file.exists():
        print(f"Loading LOB data from {lob_file}")
        df_lob = load_lob_data(lob_file)
        
        # Calculate order imbalance
        df_lob = calculate_order_imbalance(df_lob, depth=1)
        df_lob = calculate_order_imbalance(df_lob, depth=5)
        
        print(f"Loaded {len(df_lob)} LOB snapshots")
        print("\nLOB Statistics:")
        print(df_lob[['mid_price', 'spread', 'spread_bps', 'imbalance_1']].describe())
        
        # Create visualization
        plot_lob_analysis(df_lob, symbol='BTC')
    else:
        print(f"LOB file not found: {lob_file}")
    
    if trade_file.exists():
        print(f"\nLoading trade data from {trade_file}")
        df_trades = load_trade_data(trade_file)
        
        print(f"Loaded {len(df_trades)} trades")
        print("\nTrade Statistics:")
        print(df_trades[['price', 'quantity', 'value']].describe())
        
        # Calculate OFI
        ofi_df = calculate_ofi(df_trades, window='1S')
        print("\nOFI Statistics (1-second window):")
        print(ofi_df[['ofi', 'ofi_normalized']].describe())
        
        # Create visualization
        plot_trade_analysis(df_trades, symbol='BTC')
    else:
        print(f"Trade file not found: {trade_file}")

if __name__ == '__main__':
    main()
