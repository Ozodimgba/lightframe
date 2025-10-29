use crate::runtime::runtime::Runtime;
use crate::streaming::StreamingRuntime;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub runtime: Arc<Runtime>,
    pub streaming_runtime: Arc<StreamingRuntime>,
}

impl AppState {
    pub fn new(runtime: Runtime, streaming_runtime: StreamingRuntime) -> Self {
        Self {
            runtime: Arc::new(runtime),
            streaming_runtime: Arc::new(streaming_runtime),
        }
    }

    pub fn new_from_streaming(streaming_runtime: StreamingRuntime) -> Self {
        let runtime = streaming_runtime.runtime().clone();
        Self {
            runtime,
            streaming_runtime: Arc::new(streaming_runtime),
        }
    }
}
