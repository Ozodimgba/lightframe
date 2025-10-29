use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct RegisterModuleRequest {
    /// Base64-encoded WASM bytecode
    #[serde(with = "base64_serde")]
    pub wasm_bytes: Vec<u8>,
}

#[derive(Debug, Serialize)]
pub struct RegisterModuleResponse {
    pub module_id: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct RemoveModuleResponse {
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct InitFunctionRequest {
    pub module_id: String,
    pub tap_ip: String, // Will be parsed as Ipv4Addr
}

#[derive(Debug, Serialize)]
pub struct InitFunctionResponse {
    pub function_id: String,
    pub module_id: String,
    pub tap_ip: String,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteFunctionRequest {
    pub args: String,
}

#[derive(Debug, Serialize)]
pub struct ExecuteFunctionResponse {
    pub result: String,
    pub execution_time_ms: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct StopFunctionResponse {
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct RemoveFunctionResponse {
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

#[derive(Debug, Serialize)]
pub struct RuntimeStatusResponse {
    pub active_modules: usize,
    pub active_functions: usize,
    pub max_functions: usize,
    pub vcpus: usize,
    pub total_memory: usize,
}

#[derive(Debug, Deserialize)]
pub struct SubscribeFunctionRequest {
    pub accounts: Vec<String>,
    pub programs: Vec<String>,
    pub custom_events: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SubscribeFunctionResponse {
    pub function_id: String,
    pub subscriptions: SubscriptionInfo,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct SubscriptionInfo {
    pub accounts: Vec<String>,
    pub programs: Vec<String>,
    pub custom_events: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct UnsubscribeFunctionResponse {
    pub function_id: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ListSourcesResponse {
    pub sources: Vec<SourceInfo>,
}

#[derive(Debug, Serialize)]
pub struct SourceInfo {
    pub id: String,
    pub source_type: String,
}

#[derive(Debug, Deserialize)]
pub struct AddMockSourceRequest {
    pub id: String,
    pub interval_ms: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct AddSourceResponse {
    pub source_id: String,
    pub source_type: String,
    pub message: String,
}

mod base64_serde {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use serde::{Deserialize, Deserializer, Serializer};

    #[allow(dead_code)]
    pub fn serialize<S>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&STANDARD.encode(bytes))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<u8>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        STANDARD.decode(s).map_err(serde::de::Error::custom)
    }
}
