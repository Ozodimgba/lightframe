use super::{handlers, state::AppState};
use axum::{
    Router,
    routing::{delete, get, post},
};

/// Create the complete API router with all routes configured
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Health and status endpoints
        .route("/health", get(handlers::health_check))
        .route("/status", get(handlers::get_runtime_status))
        // Module management
        .route("/modules", post(handlers::register_module))
        .route("/modules/{id}", delete(handlers::remove_module))
        // Function management
        .route("/functions", post(handlers::init_function))
        .route("/functions/{id}", delete(handlers::remove_function))
        .route("/functions/{id}/execute", post(handlers::execute_function))
        .route("/functions/{id}/stop", post(handlers::stop_function))
        // Streaming subscriptions
        .route(
            "/functions/{id}/subscribe",
            post(handlers::subscribe_function),
        )
        .route(
            "/functions/{id}/unsubscribe",
            post(handlers::unsubscribe_function),
        )
        // Event sources
        .route("/sources", get(handlers::list_sources))
        .route("/sources/mock", post(handlers::add_mock_source))
        .with_state(state)
}
