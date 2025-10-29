# Lightframe

A streaming serverless wasm runtime for solana. no request/response overhead, no polling, just events flowing through wasm workers that do actual work.

## What is this
You know how traditional rpc's work? client makes http request, waits, gets base64 blob, deserializes it client-side? yeah, we're not doing that.

Lightframe runs wasm workers that subscribe to events (account updates, transactions, whatever) and process them *as they happen*. workers read binary data, deserialize borsh/bincode natively, and push parsed results downstream. zero http roundtrips during execution.

Think: "what if your rpc node could run custom code that auto-executes when accounts change?"

## Why though
Remember that Alessandro's tweet about rpc not being request/response? about colocating app code with rpc state? about eliminating parsing overhead?
```
current: validator → geyser → rpc server caches → client requests → http → base64 → client deserializes

lightframe: validator → geyser → wasm worker → parsed json → push to client (no request/response)
```

This is the good version. Workers sit next to the data, process it in binary, and stream results out.

## What you get

- **event sources** - plug in geyser, mock sources, webhooks, whatever
- **wasm workers** - sandboxed functions that process events
- **binary i/o** - workers read from disk with filesystem mounting
- **native deserialization** - borsh/bincode in wasm, not client-side
- **streaming runtime** - events route to subscribed workers automatically
- **http api** - rest endpoints for managing workers and subscriptions
- **zero-copy execution** - no json serialization between layers

## Architecture
```
event source → streaming runtime → router → wasm workers → outputs
     ↓
  (geyser, mock, etc)
```

workers are just wasm components that export a `run(args: string) -> string` function. they can:
- read files (with explicit mounts)
- deserialize binary account data
- parse program-specific formats
- return json to whoever's listening

the runtime handles:
- loading wasm modules
- initializing function instances
- routing events to subscribers
- managing resource limits (memory, cpu)
- filesystem sandboxing

## Quick start
```bash
# build it
cargo build --release

# create a mock account database (binary format)
cargo run --example create_account_db

# run the streaming test
cargo run --example test_account_worker

# start the server
cargo run --release -- --cpus 4 --memory-mb 100 --func-cap 25
```

server exposes:
```
POST   /modules                      - upload wasm module
POST   /functions                    - initialize worker instance
POST   /functions/:id/subscribe      - subscribe to events
POST   /functions/:id/execute        - direct execution (request/response)
DELETE /functions/:id                - cleanup
GET    /status                       - runtime metrics
```

## Example: Account worker

workers process solana accounts in binary format:
```rust
// worker reads from mounted filesystem
let account = read_account_from_db("/data/accounts.db", index)?;

// deserialize with borsh
let wallet = SplitWalletAccount::try_from_slice(&account.data)?;

// return parsed json
Ok(json!({
    "authority": bs58::encode(wallet.authority),
    "balance": wallet.balance,
    "split_percentage": wallet.split_percentage as f64 / 100.0,
}))
```

subscribe the worker:
```bash
curl -X POST http://localhost:8080/functions/abc123/subscribe \
  -d '{"accounts": ["SomeAccount"], "custom_events": []}'
```

now it auto-executes whenever those accounts update. no polling, no http overhead.

## Filesystem mounting

wasm is sandboxed by default. you explicitly grant access:
```rust
// in runtime
preopened_dir("./test-data", "/data", READ_ONLY)

// worker sees
File::open("/data/accounts.db")  // works
File::open("/etc/passwd")         // nope
```

perfect for running untrusted code safely.

## Event sources

pluggable architecture. implement `EventSource` trait:
```rust
#[async_trait]
pub trait EventSource: Send + Sync {
    async fn start(&mut self) -> Result<(), SourceError>;
    async fn next_event(&mut self) -> Option<Event>;
    fn id(&self) -> &str;
    fn source_type(&self) -> &str;
}
```

then plug it in:
```rust
streaming_runtime.add_source(Box::new(GeyserSource::new(config))).await?;
```

ships with mock sources for testing. real sources (geyser, chainsmoker) tbd.

## Use cases

- **custom rpc parsing** - deploy wasm parsers for any program
- **real-time dashboards** - workers push updates to websockets
- **alerting** - trigger on specific account states
- **indexing** - process transactions as they land
- **data pipelines** - chain multiple workers together

basically: whenever you'd normally poll an rpc endpoint, use this instead.

## Project context

Part of kilimanjaro - tools for fixing solana's read layer:
- [osoh](https://github.com/Ozodimgba/osoh) - ???
- [chainsmoker](https://github.com/Ozodimgba/chainsmoker) - shred streaming

Lightframe is the execution layer. Workers run code. Sources feed them data.

## Technical details

- **runtime**: wasmtime component model
- **concurrency**: dashmap for lock-free data structures
- **networking**: axum for http, tokio for async
- **serialization**: borsh for solana accounts, serde_json for api
- **isolation**: wasi sandboxing with explicit capability grants

Workers run in separate wasm instances with:
- memory limits (configurable per function)
- cpu quotas (round-robin across vcpus)
- filesystem restrictions (mount points only)

## Status

Works. Tested with binary account databases and borsh deserialization. Http api partially implemented. Websockets not done yet.

Todo:
- [ ] finish http api endpoints
- [ ] websocket streaming
- [ ] real event sources (geyser, chainsmoker)
- [ ] worker hot-reloading
- [ ] metrics/monitoring
- [ ] multi-tenancy fixes

## Prior art

- atlas rpcx - the inspiration
- cloudflare workers - serverless execution model
- firecracker - the isolation approach (but wasm)
