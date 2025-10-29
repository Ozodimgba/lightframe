use clap::Parser;
use lightframe::{AppState, Runtime, StreamingRuntime, create_router};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug, Parser)]
#[clap(name = "lightframe", version, about = "WebAssembly Serverless Runtime")]
pub struct Args {
    /// IP address to bind the server to
    #[clap(short, long, default_value = "127.0.0.1")]
    ip_address: String,

    /// Port to listen on
    #[clap(short, long, default_value = "8080")]
    port: u16,

    /// Number of CPU cores to use
    #[clap(short, long, default_value = "4")]
    cpus: usize,

    /// Total memory size in MB
    #[clap(short, long, default_value = "100")]
    memory_mb: usize,

    /// Maximum number of concurrent functions
    #[clap(short, long, default_value = "25")]
    func_cap: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "lightframe=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Parse CLI arguments
    let args = Args::parse();

    // Build the runtime
    let runtime = build_runtime(&args)?;
    tracing::info!(
        "Runtime initialized: {} vCPUs, {}MB memory, {} max functions",
        args.cpus,
        args.memory_mb,
        args.func_cap
    );

    // Create streaming runtime
    let (streaming_runtime, _output_rx) = StreamingRuntime::new(runtime);
    tracing::info!("Streaming runtime initialized");

    // Create application state
    let state = AppState::new_from_streaming(streaming_runtime);

    // Create router with all routes
    let app = create_router(state);

    // Bind to address
    let addr = SocketAddr::new(args.ip_address.parse()?, args.port);
    let listener = TcpListener::bind(&addr).await?;

    tracing::info!("  Lightframe server listening on http://{}", addr);
    tracing::info!("  API documentation:");
    tracing::info!("  GET  /health                       - Health check");
    tracing::info!("  GET  /status                       - Runtime status");
    tracing::info!("  POST /modules                      - Register module");
    tracing::info!("  DELETE /modules/:id                - Remove module");
    tracing::info!("  POST /functions                    - Initialize function");
    tracing::info!("  POST /functions/:id/execute        - Execute function");
    tracing::info!("  POST /functions/:id/stop           - Stop function");
    tracing::info!("  DELETE /functions/:id              - Remove function");
    tracing::info!("  POST /functions/:id/subscribe      - Subscribe to events");
    tracing::info!("  POST /functions/:id/unsubscribe    - Unsubscribe from events");
    tracing::info!("  GET  /sources                      - List event sources");
    tracing::info!("  POST /sources/mock                 - Add mock source");

    // Start the server
    axum::serve(listener, app).await?;

    Ok(())
}

fn build_runtime(args: &Args) -> anyhow::Result<Runtime> {
    let memory_bytes = args.memory_mb * 1024 * 1024;

    Runtime::new()
        .set_cpus(args.cpus)
        .set_total_memory_size(memory_bytes)
        .set_max_functions_number(args.func_cap)
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build runtime: {}", e))
}
