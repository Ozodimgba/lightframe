use lightframe::{
    Runtime, StreamingRuntime, Subscription,
    source::{Event, mock::MockSource},
};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt::init();

    println!("e2e streaming test with wasm compiled worker");

    println!("Step 1: Creating runtime...");
    let runtime = Runtime::new()
        .set_cpus(2)
        .set_total_memory_size(50 * 1024 * 1024)
        .set_max_functions_number(10)
        .build()?;

    println!("Step 2: Creating streaming runtime...");
    let (streaming_runtime, mut output_rx) = StreamingRuntime::new(runtime);

    println!("Step 3: Loading WASM module...");
    let wasm_bytes = std::fs::read("./examples/echo-parser/target/wasm32-wasip1/release/echo_parser.wasm")
        .map_err(|e| format!("Failed to read WASM file. Did you run 'cd examples/echo-parser && cargo component build --release'? Error: {}", e))?;

    let module_id = streaming_runtime
        .runtime()
        .register_module(wasm_bytes)
        .await?;
    println!("Module registered: {}", module_id);

    println!("Step 4: Initializing function...");
    let func_id = streaming_runtime
        .runtime()
        .init_function(module_id, "127.0.0.1".parse()?)
        .await?;
    println!("Function initialized: {}", func_id);

    println!("Step 5: Subscribing to events...");
    streaming_runtime.subscribe(
        func_id.clone(),
        Subscription {
            accounts: vec!["TestAccount".to_string()],
            programs: vec![],
            custom_events: vec!["test-event".to_string()],
        },
    );
    println!("Subscribed to: TestAccount, test-event");

    println!("Step 6: Starting mock event source...");
    let (source, producer) = MockSource::new("test-source".to_string());
    streaming_runtime
        .add_source(Box::new(source))
        .await
        .map_err(|e| format!("Failed to add source: {}", e))?;
    println!("Mock source started");

    println!("Step 7: Starting output listener...");
    let listener_handle = tokio::spawn(async move {
        let mut count = 0;
        while let Some(output) = output_rx.recv().await {
            count += 1;
            println!("Event #{} Processed:", count);
            println!("Function ID: {}", output.function_id);

            // Pretty print the result
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&output.result) {
                println!("Result: {}", serde_json::to_string_pretty(&json).unwrap());
            } else {
                println!("Result: {}", output.result);
            }

            if count >= 3 {
                break;
            }
        }
        println!("Received {} events", count);
    });

    println!("Step 8: Emitting test events...");

    sleep(Duration::from_millis(500)).await;

    println!("Emitting AccountUpdate event...");
    producer
        .emit(Event::AccountUpdate {
            pubkey: "TestAccount".to_string(),
            data: vec![1, 2, 3, 4, 5],
            slot: 12345,
            source: "test-source".to_string(),
        })
        .await?;

    sleep(Duration::from_millis(500)).await;

    println!("Emitting Custom event...");
    producer
        .emit(Event::Custom {
            event_type: "test-event".to_string(),
            data: b"{\"message\": \"Hello from custom event\"}".to_vec(),
            source: "test-source".to_string(),
        })
        .await?;

    sleep(Duration::from_millis(500)).await;

    println!("Emitting another AccountUpdate...");
    producer
        .emit(Event::AccountUpdate {
            pubkey: "TestAccount".to_string(),
            data: vec![10, 20, 30],
            slot: 12346,
            source: "test-source".to_string(),
        })
        .await?;

    // Wait for all events to be processed
    listener_handle.await?;

    println!("=== Test Complete ===");

    Ok(())
}
