use super::error::RuntimeError;
use super::lambda;
use super::lambda::Lambda;
use dashmap::DashMap;
use nanoid::nanoid;
use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use wasmtime::component::Component;
use wasmtime::Config;
use wasmtime::Engine;
use wasmtime::OptLevel;

pub struct RuntimeBuilder {
    vcpus: Option<usize>,
    memory: Option<usize>,
    max_functions: Option<usize>,
    currently_allocated_functions: Option<usize>,
}

impl RuntimeBuilder {
    pub fn set_cpus(&mut self, vcpus: usize) -> &mut Self {
        self.vcpus = Some(vcpus);
        self
    }

    pub fn set_total_memory_size(&mut self, memory_size: usize) -> &mut Self {
        self.memory = Some(memory_size);
        self
    }

    pub fn set_max_functions_number(&mut self, size: usize) -> &mut Self {
        self.max_functions = Some(size);
        self
    }

    pub fn build(&self) -> Result<Runtime, RuntimeError> {
        let mut engines_config = Config::new();
        engines_config
            .async_support(true)
            .wasm_component_model(true)
            .cranelift_opt_level(OptLevel::SpeedAndSize);
        let engines: Vec<Arc<Engine>> = self.gen_engines(self.vcpus.unwrap(), &engines_config)?;

        Ok(Runtime {
            vcpus: self.vcpus.unwrap(),
            memory: self.memory.unwrap(),
            max_functions: self.max_functions.unwrap(),
            // AtomicUsize directly, no Arc wrapper
            currently_allocated_functions: AtomicUsize::new(
                self.currently_allocated_functions.unwrap(),
            ),
            engines: Arc::new(engines),
            // AtomicUsize for lock-free rotation
            engine_rotatory_index: AtomicUsize::new(0),
            // DashMap without Arc wrapper
            modules: DashMap::new(),
            functions: DashMap::new(),
        })
    }

    fn gen_engines(
        &self,
        num: usize,
        config: &wasmtime::Config,
    ) -> Result<Vec<Arc<Engine>>, RuntimeError> {
        let mut engines = Vec::with_capacity(num); // PERF: Pre-allocate capacity
        for _ in 0..num {
            let engine = Arc::new(Engine::new(config).map_err(|_| RuntimeError::EngineInitError)?);
            engines.push(engine);
        }
        Ok(engines)
    }
}

pub struct FunctionHandler {
    lambda: Lambda,
}

pub struct ModuleHandler {
    component: Arc<Component>,
}

type ModuleID = String;
type FunctionID = String;

pub struct Runtime {
    vcpus: usize,
    memory: usize,
    max_functions: usize,
    // AtomicUsize instead of Arc<RwLock<usize>>
    currently_allocated_functions: AtomicUsize,
    engines: Arc<Vec<Arc<Engine>>>,
    // AtomicUsize for lock-free round-robin
    engine_rotatory_index: AtomicUsize,
    // DashMap without Arc wrapper (already thread-safe)
    modules: DashMap<ModuleID, Arc<ModuleHandler>>,
    // Removed RwLock - no contention during execution!
    functions: DashMap<FunctionID, Arc<FunctionHandler>>,
}

#[allow(dead_code)]
impl Runtime {
    pub fn new() -> RuntimeBuilder {
        RuntimeBuilder {
            vcpus: Some(1),
            memory: Some(1024 * 1024 * 2 * 100),
            max_functions: Some(100),
            currently_allocated_functions: Some(0),
        }
    }

    pub async fn register_module(&self, bytes: Vec<u8>) -> Result<ModuleID, RuntimeError> {
        let engine = self.get_engine();
        
        let module_id = nanoid!(20, &nanoid::alphabet::SAFE);

        // Component compilation is expensive - consider AOT for frequently used modules
        let component = Arc::new(
            Component::from_binary(&engine, &bytes)
                .map_err(|_| RuntimeError::ComponentBuildError)?,
        );
        
        self.modules.insert(
            module_id.clone(),
            Arc::new(ModuleHandler { component }),
        );

        Ok(module_id)
    }


    pub async fn remove_module(&self, id: ModuleID) -> Result<(), RuntimeError> {
        // Use Option combinator instead of manual checks
        self.modules
            .remove(&id)
            .map(|_| ())
            .ok_or(RuntimeError::ModuleNotRegistered)
    }

    pub async fn init_function(
        &self,
        id: ModuleID,
        tap_ip: Ipv4Addr,
    ) -> Result<FunctionID, RuntimeError> {
        // Atomic load instead of async lock
        if self.currently_allocated_functions.load(Ordering::Acquire) >= self.max_functions {
            return Err(RuntimeError::MaxFunctionDeplaymentReached);
        }

        let component = self
            .modules
            .get(&id)
            .ok_or(RuntimeError::ComponentNotFound)?
            .value()
            .component
            .clone();

        // PERF: Consider pooling Lambda instances instead of creating new ones
        let func_mem_size = self.memory / self.max_functions;
        
        // Atomic fetch_add for lock-free increment
        let new_count = self.currently_allocated_functions.fetch_add(1, Ordering::SeqCst) + 1;
        
        // Double-check after increment (TOCTOU mitigation)
        if new_count > self.max_functions {
            self.currently_allocated_functions.fetch_sub(1, Ordering::SeqCst);
            return Err(RuntimeError::MaxFunctionDeplaymentReached);
        }

        let wasi_flags = lambda::WasiFlags::default();
        let env_vars = HashMap::new(); // Could be passed as parameter if needed
        
        // Match Lambda::new signature
        // - Dereference Arc<Component> to get Component
        // - Wrap tap_ip in Some() for Option<Ipv4Addr>
        // - Add env_vars HashMap
        // - No .await - it's not async
        let lambda = Lambda::new(
            (*component).clone(),  // Dereference Arc and clone Component
            func_mem_size,
            Some(tap_ip),  // Wrap in Some for Option<Ipv4Addr>
            wasi_flags,
            env_vars,             // Empty HashMap for now
        )
        .map_err(|e| RuntimeError::FunctionInitError(e.to_string()))?;

        let func_id = nanoid!(10, &nanoid::alphabet::SAFE);
        
        // PERF: nanoid collision is statistically impossible with 10 chars
        // Consider removing this check if performance critical
        if self.functions.contains_key(&func_id) {
            self.currently_allocated_functions.fetch_sub(1, Ordering::SeqCst);
            return Err(RuntimeError::FunctionAlreadyInitialized);
        }

        // No RwLock wrapper - just Arc<FunctionHandler>
        self.functions.insert(
            func_id.clone(),
            Arc::new(FunctionHandler { lambda }),
        );

        Ok(func_id)
    }

    pub async fn remove_function(&self, func_id: FunctionID) -> bool {
        // Decrement counter when removing function
        if let Some(_) = self.functions.remove(&func_id) {
            self.currently_allocated_functions.fetch_sub(1, Ordering::SeqCst);
            true
        } else {
            false
        }
    }

    pub async fn exec_function(
        &self,
        func_id: FunctionID,
        args: &str,
    ) -> Result<String, RuntimeError> {
        // Direct access without RwLock
        let func_handler = self
            .functions
            .get(&func_id)
            .ok_or(RuntimeError::FunctionNotRegistered)?
            .value()
            .clone();

        // PERF CRITICAL: No locks held during execution!
        // Previous code held RwLock throughout lambda.run() which blocked all other access
        // Now functions execute concurrently without contention
        let result = func_handler
            .lambda
            .run(args)
            .await
            .map_err(|e| RuntimeError::FunctionExecError(e.to_string()))?;

        Ok(result)
    }

    pub async fn stop_function(&self, func_id: FunctionID) -> Result<(), RuntimeError> {
        // Direct access without RwLock
        let func_handler = self
            .functions
            .get(&func_id)
            .ok_or(RuntimeError::FunctionNotRegistered)?
            .value()
            .clone();

        func_handler
            .lambda
            .stop()
            .await
            .map_err(|e| RuntimeError::FunctionStopError(e.to_string()))?;

        Ok(())
    }

    // Lock-free round-robin engine selection
    fn get_engine(&self) -> Arc<Engine> {
        // fetch_update provides atomic compare-and-swap
        let index = self
            .engine_rotatory_index
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |current| {
                Some((current + 1) % self.vcpus)
            })
            .unwrap(); // Safe: closure always returns Some

        // Index is always valid due to modulo operation
        Arc::clone(&self.engines[index])
    }

    // Helper methods for API status endpoint
    pub fn module_count(&self) -> usize {
        self.modules.len()
    }

    pub fn function_count(&self) -> usize {
        self.functions.len()
    }

    pub fn max_functions(&self) -> usize {
        self.max_functions
    }

    pub fn vcpus(&self) -> usize {
        self.vcpus
    }

    pub fn total_memory(&self) -> usize {
        self.memory
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Runtime::new()
            .set_cpus(4)
            .set_total_memory_size(1024 * 1024 * 100)
            .set_max_functions_number(25)
            .build()
            .unwrap()
    }
}