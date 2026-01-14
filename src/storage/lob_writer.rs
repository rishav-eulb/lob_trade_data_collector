use crate::storage::schema::lob_schema;
use crate::types::{CollectorError, LOBSnapshot, Result};
use arrow::array::{
    ArrayRef, StringArray, TimestampMicrosecondArray, UInt32Array,
};
use arrow::record_batch::RecordBatch;
use parquet::arrow::ArrowWriter;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::basic::{Compression, Encoding};
use parquet::file::properties::{WriterProperties, WriterVersion};
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

pub struct LOBParquetWriter {
    buffer: Vec<LOBSnapshot>,
    buffer_capacity: usize,
    output_path: String,
    writer_properties: WriterProperties,
}

impl LOBParquetWriter {
    pub fn new(output_path: String, buffer_capacity: usize) -> Self {
        // Configure writer properties with ZSTD compression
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

    /// Add a snapshot to the buffer
    pub fn add_snapshot(&mut self, snapshot: LOBSnapshot) -> Result<bool> {
        self.buffer.push(snapshot);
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

        let mut writer = ArrowWriter::try_new(file, lob_schema(), Some(self.writer_properties.clone()))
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
            "Flushed {} LOB snapshots to {} (total: {} batches)",
            count,
            self.output_path,
            existing_batches.len()
        );

        self.buffer.clear();
        Ok(count)
    }

    /// Create Arrow RecordBatch from buffered snapshots
    fn create_record_batch(&self) -> Result<RecordBatch> {
        let mut timestamps = Vec::with_capacity(self.buffer.len());
        let mut symbols = Vec::with_capacity(self.buffer.len());
        let mut bid_prices_lists = Vec::with_capacity(self.buffer.len());
        let mut bid_quantities_lists = Vec::with_capacity(self.buffer.len());
        let mut ask_prices_lists = Vec::with_capacity(self.buffer.len());
        let mut ask_quantities_lists = Vec::with_capacity(self.buffer.len());
        let mut bid_counts = Vec::with_capacity(self.buffer.len());
        let mut ask_counts = Vec::with_capacity(self.buffer.len());

        for snapshot in &self.buffer {
            timestamps.push(snapshot.timestamp_us);
            symbols.push(snapshot.symbol.clone());

            let bid_prices: Vec<f64> = snapshot.bids.iter().map(|l| l.price).collect();
            let bid_quantities: Vec<f64> = snapshot.bids.iter().map(|l| l.quantity).collect();
            let ask_prices: Vec<f64> = snapshot.asks.iter().map(|l| l.price).collect();
            let ask_quantities: Vec<f64> = snapshot.asks.iter().map(|l| l.quantity).collect();

            bid_prices_lists.push(Some(bid_prices));
            bid_quantities_lists.push(Some(bid_quantities));
            ask_prices_lists.push(Some(ask_prices));
            ask_quantities_lists.push(Some(ask_quantities));

            bid_counts.push(snapshot.bid_count);
            ask_counts.push(snapshot.ask_count);
        }

        // Create arrays
        let timestamp_array = TimestampMicrosecondArray::from(timestamps);
        let symbol_array = StringArray::from(symbols);

        // Create list arrays for prices and quantities
        let bid_prices_array = create_list_array(bid_prices_lists)?;
        let bid_quantities_array = create_list_array(bid_quantities_lists)?;
        let ask_prices_array = create_list_array(ask_prices_lists)?;
        let ask_quantities_array = create_list_array(ask_quantities_lists)?;

        let bid_count_array = UInt32Array::from(bid_counts);
        let ask_count_array = UInt32Array::from(ask_counts);

        let batch = RecordBatch::try_new(
            lob_schema(),
            vec![
                Arc::new(timestamp_array) as ArrayRef,
                Arc::new(symbol_array) as ArrayRef,
                bid_prices_array,
                bid_quantities_array,
                ask_prices_array,
                ask_quantities_array,
                Arc::new(bid_count_array) as ArrayRef,
                Arc::new(ask_count_array) as ArrayRef,
            ],
        )
        .map_err(|e| CollectorError::Arrow(e.to_string()))?;

        Ok(batch)
    }
}

/// Helper function to create list arrays
fn create_list_array(data: Vec<Option<Vec<f64>>>) -> Result<ArrayRef> {
    let mut list_builder = arrow::array::ListBuilder::new(arrow::array::Float64Builder::new());

    for values_opt in data {
        if let Some(values) = values_opt {
            for value in values {
                list_builder.values().append_value(value);
            }
            list_builder.append(true);
        } else {
            list_builder.append(false);
        }
    }

    Ok(Arc::new(list_builder.finish()))
}
