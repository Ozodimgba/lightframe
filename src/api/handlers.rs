use super::{
    error::{ApiError, ApiResult},
    models::*,
    state::AppState,
};
use axum::{
    extract::{Path, State},
    Json,
};
use std::time::Instant;
use tracing::{info, warn};

/// Health check endpoint
pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Get runtime status and metrics
pub async fn get_runtime_status(State(state): State<AppState>) -> Json<RuntimeStatusResponse> {
    let runtime = &state.runtime;
    
    Json(RuntimeStatusResponse {
        active_modules: runtime.module_count(),
        active_functions: runtime.function_count(),
        max_functions: runtime.max_functions(),
        vcpus: runtime.vcpus(),
        total_memory: runtime.total_memory(),
    })
}

/// Register a new WASM module
pub async fn register_module(
    State(state): State<AppState>,
    Json(req): Json<RegisterModuleRequest>,
) -> ApiResult<Json<RegisterModuleResponse>> {
    info!("Registering new module ({} bytes)", req.wasm_bytes.len());

    let module_id = state.runtime.register_module(req.wasm_bytes).await?;

    info!("Module registered successfully: {}", module_id);

    Ok(Json(RegisterModuleResponse {
        module_id: module_id.clone(),
        message: format!("Module {} registered successfully", module_id),
    }))
}

/// Remove a registered module
pub async fn remove_module(
    State(state): State<AppState>,
    Path(module_id): Path<String>,
) -> ApiResult<Json<RemoveModuleResponse>> {
    info!("Removing module: {}", module_id);

    state.runtime.remove_module(module_id.clone()).await?;

    info!("Module removed successfully: {}", module_id);

    Ok(Json(RemoveModuleResponse {
        message: format!("Module {} removed successfully", module_id),
    }))
}

/// Initialize a new function instance from a module
pub async fn init_function(
    State(state): State<AppState>,
    Json(req): Json<InitFunctionRequest>,
) -> ApiResult<Json<InitFunctionResponse>> {
    info!(
        "Initializing function from module {} with tap_ip {}",
        req.module_id, req.tap_ip
    );

    let tap_ip = req.tap_ip.parse()?;
    let function_id = state.runtime.init_function(req.module_id.clone(), tap_ip).await?;

    info!("Function initialized successfully: {}", function_id);

    Ok(Json(InitFunctionResponse {
        function_id: function_id.clone(),
        module_id: req.module_id,
        tap_ip: req.tap_ip,
        message: format!("Function {} initialized successfully", function_id),
    }))
}

/// Execute a function
pub async fn execute_function(
    State(state): State<AppState>,
    Path(function_id): Path<String>,
    Json(req): Json<ExecuteFunctionRequest>,
) -> ApiResult<Json<ExecuteFunctionResponse>> {
    info!("Executing function: {} with args: {}", function_id, req.args);

    let start = Instant::now();
    let result = state.runtime.exec_function(function_id.clone(), &req.args).await?;
    let execution_time_ms = start.elapsed().as_millis() as u64;

    info!(
        "Function {} executed successfully in {}ms",
        function_id, execution_time_ms
    );

    Ok(Json(ExecuteFunctionResponse {
        result,
        execution_time_ms: Some(execution_time_ms),
    }))
}

/// Stop a running function
pub async fn stop_function(
    State(state): State<AppState>,
    Path(function_id): Path<String>,
) -> ApiResult<Json<StopFunctionResponse>> {
    info!("Stopping function: {}", function_id);

    state.runtime.stop_function(function_id.clone()).await?;

    info!("Function stopped successfully: {}", function_id);

    Ok(Json(StopFunctionResponse {
        message: format!("Function {} stopped successfully", function_id),
    }))
}

/// Remove a function instance
pub async fn remove_function(
    State(state): State<AppState>,
    Path(function_id): Path<String>,
) -> ApiResult<Json<RemoveFunctionResponse>> {
    info!("Removing function: {}", function_id);

    let removed = state.runtime.remove_function(function_id.clone()).await;

    if removed {
        info!("Function removed successfully: {}", function_id);
        Ok(Json(RemoveFunctionResponse {
            message: format!("Function {} removed successfully", function_id),
        }))
    } else {
        warn!("Function not found: {}", function_id);
        Err(ApiError::NotFound(format!("Function {} not found", function_id)))
    }
}