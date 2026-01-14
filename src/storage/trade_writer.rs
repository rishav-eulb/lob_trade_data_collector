use crate::storage::schema::trade_schema;
use crate::types::{CollectorError, Result, Trade};
use arrow::array::{ArrayRef, Float64Array, StringArray, TimestampMicrosecondArray, UInt64Array};
use arrow::record_batch::RecordBatch;
use parquet::arrow::ArrowWriter;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::basic::{Compression, Encoding};
use parquet::file::properties::{WriterProperties, WriterVersion};
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

pub struct TradeParquetWriter {
    buffer: Vec<Trade>,
    buffer_capacity: usize,
    output_path: String,
    writer_properties: WriterProperties,
}

impl TradeParquetWriter {
    pub fn new(output_path: String, buffer_capacity: usize) -> Self {
        let writer_properties = WriterProperties::builder()
            .set_compression(Compression::ZSTD(parquet::basic::ZstdLevel::default()))
            .set_encoding(Encoding::PLAIN)
            .set_writer_version(WriterVersion::PARQUET_2_0)
            .set_dictionary_enabled(true)
            .build();

        Self {
            buffer: Vec::with_capacity(buffer_capacity),
            buffer_capacity,
            output_path,
            writer_properties,
        }
    }

    /// Add a trade to the buffer
    pub fn add_trade(&mut self, trade: Trade) -> Result<bool> {
        self.buffer.push(trade);
        Ok(self.buffer.len() >= self.buffer_capacity)
    }

    /// Check if buffer should be flushed
    pub fn should_flush(&self) -> bool {
        self.buffer.len() >= self.buffer_capacity
    }

    /// Get current buffer size
    pub fn buffer_size(&self) -> usize {
        self.buffer.len()
    }

    /// Flush buffer to Parquet file
    pub async fn flush(&mut self) -> Result<usize> {
        if self.buffer.is_empty() {
            return Ok(0);
        }

        let count = self.buffer.len();
        let batch = self.create_record_batch()?;

        // Create parent directory if it doesn't exist
        if let Some(parent) = Path::new(&self.output_path).parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| CollectorError::Io(e))?;
        }

        // Read existing data if file exists
        let mut existing_batches = Vec::new();
        if Path::new(&self.output_path).exists() {
            match File::open(&self.output_path) {
                Ok(file) => {
                    match ParquetRecordBatchReaderBuilder::try_new(file) {
                        Ok(reader_builder) => {
                            match reader_builder.build() {
                                Ok(mut reader) => {
                                    while let Some(batch_result) = reader.next() {
                                        match batch_result {
                                            Ok(batch) => existing_batches.push(batch),
                                            Err(e) => {
                                                log::warn!("Error reading existing parquet file: {}, will overwrite", e);
                                                existing_batches.clear();
                                                break;
                                            }
                                        }
                                    }
                                }
                                Err(e) => {
                                    log::warn!("Error building parquet reader: {}, will overwrite", e);
                                }
                            }
                        }
                        Err(e) => {
                            log::warn!("Error creating parquet reader builder: {}, will overwrite", e);
                        }
                    }
                }
                Err(e) => {
                    log::warn!("Error opening existing file: {}, will create new file", e);
                }
            }
        }

        // Combine existing batches with new batch
        existing_batches.push(batch);

        // Write all batches to file
        let file = File::create(&self.output_path)
            .map_err(|e| CollectorError::ParquetWrite(e.to_string()))?;

        let mut writer = ArrowWriter::try_new(file, trade_schema(), Some(self.writer_properties.clone()))
            .map_err(|e| CollectorError::ParquetWrite(e.to_string()))?;

        for batch in &existing_batches {
            writer
                .write(batch)
                .map_err(|e| CollectorError::ParquetWrite(e.to_string()))?;
        }

        writer
            .close()
            .map_err(|e| CollectorError::ParquetWrite(e.to_string()))?;

        log::info!(
            "Flushed {} trades to {} (total: {} batches)",
            count,
            self.output_path,
            existing_batches.len()
        );

        self.buffer.clear();
        Ok(count)
    }

    /// Create Arrow RecordBatch from buffered trades
    fn create_record_batch(&self) -> Result<RecordBatch> {
        let mut timestamps = Vec::with_capacity(self.buffer.len());
        let mut symbols = Vec::with_capacity(self.buffer.len());
        let mut prices = Vec::with_capacity(self.buffer.len());
        let mut quantities = Vec::with_capacity(self.buffer.len());
        let mut sides = Vec::with_capacity(self.buffer.len());
        let mut trade_ids = Vec::with_capacity(self.buffer.len());
        let mut hashes = Vec::with_capacity(self.buffer.len());

        for trade in &self.buffer {
            timestamps.push(trade.timestamp_us);
            symbols.push(trade.symbol.clone());
            prices.push(trade.price);
            quantities.push(trade.quantity);
            sides.push(trade.side.to_string());
            trade_ids.push(trade.trade_id);
            hashes.push(trade.hash.clone());
        }

        // Create arrays
        let timestamp_array = TimestampMicrosecondArray::from(timestamps);
        let symbol_array = StringArray::from(symbols);
        let price_array = Float64Array::from(prices);
        let quantity_array = Float64Array::from(quantities);
        let side_array = StringArray::from(sides);
        let trade_id_array = UInt64Array::from(trade_ids);
        let hash_array = StringArray::from(hashes);

        let batch = RecordBatch::try_new(
            trade_schema(),
            vec![
                Arc::new(timestamp_array) as ArrayRef,
                Arc::new(symbol_array) as ArrayRef,
                Arc::new(price_array) as ArrayRef,
                Arc::new(quantity_array) as ArrayRef,
                Arc::new(side_array) as ArrayRef,
                Arc::new(trade_id_array) as ArrayRef,
                Arc::new(hash_array) as ArrayRef,
            ],
        )
        .map_err(|e| CollectorError::Arrow(e.to_string()))?;

        Ok(batch)
    }
}
