use lightframe::{
    Runtime, StreamingRuntime,
    source::{Event, mock::MockSource},
};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    tracing_subscriber::fmt::init();

    println!("Step 1: Creating runtime...");
    let runtime = Runtime::new()
        .set_cpus(2)
        .set_total_memory_size(10 * 1024 * 1024)
        .set_max_functions_number(10)
        .build()?;

    println!("Step 2: Creating streaming runtime...");
    let (streaming_runtime, _output_rx) = StreamingRuntime::new(runtime);

    println!("Step 3: Creating mock source...");
    let (source, producer) = MockSource::new("test-source".to_string());
    streaming_runtime
        .add_source(Box::new(source))
        .await
        .map_err(|e| format!("Failed to add source: {}", e))?;

    println!("Step 4: Emitting test event...");
    producer
        .emit(Event::AccountUpdate {
            pubkey: "TestAccount".to_string(),
            data: vec![1, 2, 3],
            slot: 100,
            source: "test-source".to_string(),
        })
        .await?;

    println!("Step 5: Waiting for events (2 seconds)...");
    sleep(Duration::from_secs(2)).await;

    println!("Test complete!");

    Ok(())
}
