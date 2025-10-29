// src/source/mod.rs
use async_trait::async_trait;

/// Generic event that can come from any source
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Event {
    AccountUpdate {
        pubkey: String,
        data: Vec<u8>,
        slot: u64,
        source: String,
    },
    Transaction {
        signature: String,
        slot: u64,
        data: Vec<u8>,
        source: String,
    },
    Slot {
        slot: u64,
        parent: Option<u64>,
        source: String,
    },
    Custom {
        event_type: String,
        data: Vec<u8>,
        source: String,
    },
}

/// Trait that any event source must implement
#[async_trait]
pub trait EventSource: Send + Sync {
    /// Start the event source
    async fn start(&mut self) -> Result<(), SourceError>;

    /// Stop the event source
    async fn stop(&mut self) -> Result<(), SourceError>;

    /// Receive next event (returns None when stopped)
    async fn next_event(&mut self) -> Option<Event>;

    /// Unique identifier for this source
    fn id(&self) -> &str;

    /// Source type (e.g., "geyser", "mock", "chainsmoker")
    fn source_type(&self) -> &str;
}

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("Failed to start source: {0}")]
    StartError(String),

    #[error("Failed to stop source: {0}")]
    StopError(String),

    #[error("Connection error: {0}")]
    ConnectionError(String),

    #[error("Source not running")]
    NotRunning,
}

pub mod mock;
