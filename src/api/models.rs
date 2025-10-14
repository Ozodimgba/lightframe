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

mod base64_serde {
    use base64::{engine::general_purpose::STANDARD, Engine};
    use serde::{Deserialize, Deserializer, Serializer};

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