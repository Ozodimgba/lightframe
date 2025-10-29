#[allow(warnings)]
mod bindings;

use bindings::Guest;

struct Component;

impl Guest for Component {
    fn run(args: String) -> String {
        // Parse the incoming event
        match serde_json::from_str::<serde_json::Value>(&args) {
            Ok(event) => {
                let response = serde_json::json!({
                    "status": "processed",
                    "received_event": event,
                    "message": "Event processed successfully"
                });
                
                serde_json::to_string(&response).unwrap_or_else(|_| "{}".to_string())
            }
            Err(e) => {
                serde_json::json!({
                    "status": "error", 
                    "error": format!("Parse error: {}", e)
                }).to_string()
            }
        }
    }
}

bindings::export!(Component with_types_in bindings);