use lightframe::source::{Event, mock::MockSource};
use lightframe::{Runtime, StreamingRuntime, Subscription};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt::init();

    println!("Account Worker Test");

    // Step 1: Setup
    let runtime = Runtime::new()
        .set_cpus(2)
        .set_total_memory_size(50 * 1024 * 1024)
        .set_max_functions_number(10)
        .build()?;

    let (streaming_runtime, mut output_rx) = StreamingRuntime::new(runtime);

    // Step 2: Load worker
    println!("Loading account worker WASM...");
    let wasm_bytes = std::fs::read(
        "./examples/account-worker/target/wasm32-wasip1/release/account_worker.wasm",
    )?;

    let module_id = streaming_runtime
        .runtime()
        .register_module(wasm_bytes)
        .await?;
    println!("Worker registered: {}", module_id);

    // Step 3: Init function
    let func_id = streaming_runtime
        .runtime()
        .init_function(module_id, "127.0.0.1".parse()?)
        .await?;
    println!("Function initialized: {}", func_id);

    // Step 4: Subscribe to account updates
    streaming_runtime.subscribe(
        func_id.clone(),
        Subscription {
            accounts: vec!["account-db".to_string()],
            programs: vec![],
            custom_events: vec![],
        },
    );

    // Step 5: Create mock source
    let (source, producer) = MockSource::new("db-watcher".to_string());
    streaming_runtime
        .add_source(Box::new(source))
        .await
        .map_err(|e| format!("Failed to add source: {}", e))?;

    // Step 6: Listen for outputs
    tokio::spawn(async move {
        while let Some(output) = output_rx.recv().await {
            println!("Worker Output:");
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&output.result) {
                println!("{}", serde_json::to_string_pretty(&json).unwrap());
            } else {
                println!("{}", output.result);
            }
        }
    });

    // Step 7: Emit events to process different accounts
    println!("Processing accounts from database...");

    for i in 0..3 {
        println!("Processing account {}...", i);

        let input = serde_json::json!({
            "db_path": "/data/accounts.db",
            "account_index": i
        });

        producer
            .emit(Event::AccountUpdate {
                pubkey: "account-db".to_string(),
                data: serde_json::to_string(&input).unwrap().into_bytes(),
                slot: 100 + i as u64,
                source: "db-watcher".to_string(),
            })
            .await?;

        sleep(Duration::from_millis(500)).await;
    }

    sleep(Duration::from_secs(2)).await;
    println!("Test complete!");

    Ok(())
}
