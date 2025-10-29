use super::router::StreamRouter;
use crate::runtime::runtime::{FunctionID, Runtime};
use crate::source::{Event, EventSource};
use dashmap::DashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

pub struct StreamingRuntime {
    runtime: Arc<Runtime>,
    router: Arc<StreamRouter>,
    active_sources: DashMap<String, String>,
    broadcast_tx: mpsc::Sender<StreamOutput>,
}

pub struct StreamOutput {
    pub function_id: FunctionID,
    pub result: String,
    pub event: Event,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Subscription {
    pub accounts: Vec<String>,
    pub programs: Vec<String>,
    pub custom_events: Vec<String>,
}

impl StreamingRuntime {
    pub fn new(runtime: Runtime) -> (Self, mpsc::Receiver<StreamOutput>) {
        let (tx, rx) = mpsc::channel(1000);

        (
            Self {
                runtime: Arc::new(runtime),
                router: Arc::new(StreamRouter::new()),
                active_sources: DashMap::new(),
                broadcast_tx: tx,
            },
            rx,
        )
    }

    pub fn runtime(&self) -> &Arc<Runtime> {
        &self.runtime
    }

    /// Register an event source and start consuming its events
    pub async fn add_source(&self, mut source: Box<dyn EventSource>) -> Result<(), String> {
        let source_id = source.id().to_string();
        let source_type = source.source_type().to_string();

        tracing::info!("Adding {} source: {}", source_type, source_id);

        source.start().await.map_err(|e| e.to_string())?;
        self.active_sources
            .insert(source_id.clone(), source_type.clone());

        let task_source_id = source_id.clone();
        let runtime = self.runtime.clone();
        let router = self.router.clone();
        let broadcast_tx = self.broadcast_tx.clone();
        let active_sources = self.active_sources.clone();

        tokio::spawn(async move {
            while let Some(event) = source.next_event().await {
                let func_ids = router.route(&event);

                for func_id in func_ids {
                    let args = serde_json::to_string(&event).unwrap_or_default();

                    match runtime.exec_function(func_id.clone(), &args).await {
                        Ok(result) => {
                            let output = StreamOutput {
                                function_id: func_id,
                                result,
                                event: event.clone(),
                            };

                            let _ = broadcast_tx.send(output).await;
                        }
                        Err(e) => {
                            tracing::error!("Function {} execution failed: {}", func_id, e);
                        }
                    }
                }
            }

            tracing::info!("Source {} stopped producing events", task_source_id);
            active_sources.remove(&task_source_id);
        });

        Ok(())
    }

    /// Subscribe a function to events
    pub fn subscribe(&self, func_id: FunctionID, subscription: Subscription) {
        for account in subscription.accounts {
            self.router.subscribe_account(account, func_id.clone());
        }

        for event_type in subscription.custom_events {
            self.router.subscribe_custom(event_type, func_id.clone());
        }
    }

    /// Remove all subscriptions for a function
    pub fn unsubscribe(&self, func_id: &FunctionID) {
        self.router.unsubscribe_function(func_id);
    }

    /// Get list of active sources
    pub fn active_sources(&self) -> Vec<(String, String)> {
        self.active_sources
            .iter()
            .map(|e| (e.key().clone(), e.value().clone()))
            .collect()
    }
}
