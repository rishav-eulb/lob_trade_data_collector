#!/usr/bin/env python3
"""
Simple utility to count rows in parquet files
"""

import sys
from pathlib import Path
import pyarrow.parquet as pq

def count_rows(filepath):
    """Count rows in a parquet file"""
    try:
        parquet_file = pq.ParquetFile(filepath)
        num_rows = parquet_file.metadata.num_rows
        file_size = Path(filepath).stat().st_size / (1024 * 1024)  # Size in MB
        return num_rows, file_size
    except Exception as e:
        print(f"Error reading {filepath}: {e}")
        return None, None

def main():
    if len(sys.argv) < 2:
        print("Usage: python count_rows.py <parquet_file> [<parquet_file> ...]")
        print("   or: python count_rows.py --all")
        sys.exit(1)
    
    if sys.argv[1] == "--all":
        # Count all parquet files in data directory
        data_dir = Path("data")
        files = []
        if (data_dir / "lob_snapshots").exists():
            files.extend((data_dir / "lob_snapshots").glob("*.parquet"))
        if (data_dir / "trades").exists():
            files.extend((data_dir / "trades").glob("*.parquet"))
    else:
        files = [Path(f) for f in sys.argv[1:]]
    
    if not files:
        print("No parquet files found")
        sys.exit(1)
    
    total_rows = 0
    total_size = 0
    
    print(f"{'File':<50} {'Rows':>15} {'Size (MB)':>12}")
    print("-" * 80)
    
    for filepath in sorted(files):
        if not filepath.exists():
            print(f"{str(filepath):<50} {'NOT FOUND':>15}")
            continue
        
        num_rows, file_size = count_rows(filepath)
        if num_rows is not None:
            print(f"{str(filepath):<50} {num_rows:>15,} {file_size:>12.2f}")
            total_rows += num_rows
            total_size += file_size
    
    if len(files) > 1:
        print("-" * 80)
        print(f"{'TOTAL':<50} {total_rows:>15,} {total_size:>12.2f}")

if __name__ == '__main__':
    main()

