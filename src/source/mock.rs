use super::{Event, EventSource, SourceError};
use async_trait::async_trait;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tokio::sync::mpsc;
use tokio::time::{Duration, interval};

pub struct MockSource {
    id: String,
    receiver: mpsc::Receiver<Event>,
    running: Arc<AtomicBool>,
}

impl MockSource {
    /// Create a new mock source with manual event control
    pub fn new(id: String) -> (Self, MockProducer) {
        let (tx, rx) = mpsc::channel(100);
        let running = Arc::new(AtomicBool::new(false));

        let source = Self {
            id: id.clone(),
            receiver: rx,
            running: running.clone(),
        };

        let producer = MockProducer {
            id,
            sender: tx,
            running,
        };

        (source, producer)
    }

    /// Create a source that auto-generates events at an interval
    pub fn with_auto_events(id: String, interval_ms: u64) -> Self {
        let (source, producer) = Self::new(id);

        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_millis(interval_ms));
            let mut slot = 0u64;

            loop {
                ticker.tick().await;

                if !producer.is_running() {
                    break;
                }

                let event = Event::AccountUpdate {
                    pubkey: "MockAccount123".to_string(),
                    data: format!("Update at slot {}", slot).into_bytes(),
                    slot,
                    source: producer.id.clone(),
                };

                if producer.emit(event).await.is_err() {
                    break;
                }

                slot += 1;
            }
        });

        source
    }
}

#[async_trait]
impl EventSource for MockSource {
    async fn start(&mut self) -> Result<(), SourceError> {
        self.running.store(true, Ordering::Relaxed);
        tracing::info!("Mock source '{}' started", self.id);
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SourceError> {
        self.running.store(false, Ordering::Relaxed);
        tracing::info!("Mock source '{}' stopped", self.id);
        Ok(())
    }

    async fn next_event(&mut self) -> Option<Event> {
        self.receiver.recv().await
    }

    fn id(&self) -> &str {
        &self.id
    }

    fn source_type(&self) -> &str {
        "mock"
    }
}

/// Handle for manually producing events (useful in tests)
pub struct MockProducer {
    id: String,
    sender: mpsc::Sender<Event>,
    running: Arc<AtomicBool>,
}

impl MockProducer {
    pub async fn emit(&self, event: Event) -> Result<(), SourceError> {
        self.sender
            .send(event)
            .await
            .map_err(|e| SourceError::ConnectionError(e.to_string()))
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}
