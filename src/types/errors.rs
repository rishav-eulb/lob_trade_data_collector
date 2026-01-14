use thiserror::Error;

#[derive(Error, Debug)]
pub enum CollectorError {
    #[error("WebSocket error: {0}")]
    WebSocket(String),

    #[error("Parquet write error: {0}")]
    ParquetWrite(String),

    #[error("Parquet read error: {0}")]
    ParquetRead(String),

    #[error("Arrow error: {0}")]
    Arrow(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Channel send error: {0}")]
    ChannelSend(String),

    #[error("Channel receive error: {0}")]
    ChannelReceive(String),

    #[error("Hyperliquid SDK error: {0}")]
    HyperliquidSdk(String),

    #[error("Buffer full: {0}")]
    BufferFull(String),

    #[error("Invalid data: {0}")]
    InvalidData(String),

    #[error("Configuration error: {0}")]
    Configuration(String),
}

pub type Result<T> = std::result::Result<T, CollectorError>;
