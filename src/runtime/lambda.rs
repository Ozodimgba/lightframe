use super::error::LambdaError;
use std::{
    collections::HashMap,
    net::{Ipv4Addr, SocketAddr},
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use wasmtime::{
    Engine, Store, StoreLimits, StoreLimitsBuilder,
    component::{Component, Instance, Linker, TypedFunc},
};
use wasmtime_wasi::{
    DirPerms, FilePerms, IoView, ResourceTable, SocketAddrUse, WasiCtx, WasiCtxBuilder, WasiView,
};

pub struct Lambda {
    pub component: Component,
    pub memory_size: usize,
    pub tap_ip: Option<Ipv4Addr>,
    pub stop: Arc<AtomicBool>,
    pub wasi_flags: WasiFlags,
    pub env_vars: HashMap<String, String>,
}

impl IoView for LambdaState {
    fn table(&mut self) -> &mut ResourceTable {
        &mut self.resource_table
    }
}

impl WasiView for LambdaState {
    fn ctx(&mut self) -> &mut WasiCtx {
        &mut self.wasi_ctx
    }
}

pub struct LambdaState {
    wasi_ctx: WasiCtx,
    resource_table: ResourceTable,
    limiter: StoreLimits,
}

pub struct WasiFlags {
    socket_addr_check: Option<()>,
    file_mapper: Option<HashMap<String, (String, DirPerms, FilePerms)>>,
}

impl WasiFlags {
    pub fn new(
        socket_addr_check: Option<()>,
        file_mapper: Option<HashMap<String, (String, DirPerms, FilePerms)>>,
    ) -> Self {
        Self {
            socket_addr_check,
            file_mapper,
        }
    }
}

impl Default for WasiFlags {
    fn default() -> Self {
        Self {
            socket_addr_check: Some(()),
            file_mapper: None,
        }
    }
}

const MEGABYTE: usize = 1024 * 1024;

impl Lambda {
    pub fn new(
        component: Component,
        memory_size: usize,
        tap_ip: Option<Ipv4Addr>,
        wasi_flags: WasiFlags,
        env_vars: HashMap<String, String>,
    ) -> Result<Self, LambdaError> {
        if memory_size < MEGABYTE * 2 {
            return Err(LambdaError::NotEnoughtMemory);
        }

        let stop = Arc::new(AtomicBool::new(false));

        Ok(Self {
            component,
            memory_size,
            tap_ip,
            stop,
            wasi_flags,
            env_vars,
        })
    }

    pub async fn run(&self, args: &str) -> Result<String, Box<dyn std::error::Error>> {
        let engine = self.component.engine();
        let mut linker = Linker::new(engine);

        wasmtime_wasi::add_to_linker_async(&mut linker)
            .map_err(|e| LambdaError::WasiAsyncLinkerError(e.to_string()))?;

        // build fresh wasiCtx from Lambda config
        let wasi_ctx = self.build_wasi_ctx();

        let mut store = self.build_store(engine, wasi_ctx);

        // execute using Store<LambdaState>
        let instance = linker
            .instantiate_async(&mut store, &self.component)
            .await?;
        let func = self.get_func_run(&instance, &mut store)?;
        let result = func.call_async(&mut store, (args,)).await?;

        Ok(result.0)
    }

    fn build_wasi_ctx(&self) -> WasiCtx {
        let mut wasictx = WasiCtxBuilder::new();
        if let Some(_) = self.wasi_flags.socket_addr_check {
            let ip_checker = self.gen_check_ip_closure();
            wasictx.socket_addr_check(ip_checker);
        }

        // Mount test-data directory for account database access
        if std::path::Path::new("./test-data").exists() {
            wasictx
                .preopened_dir("./test-data", "/data", DirPerms::READ, FilePerms::READ)
                .ok(); // Ignore errors if mounting fails
        }

        if let Some(map) = &self.wasi_flags.file_mapper {
            for (host, guest) in map.iter() {
                let guest_path = guest.0.clone();
                let dir_perms = guest.1;
                let file_perms = guest.2;
                wasictx
                    .preopened_dir(host, guest_path, dir_perms, file_perms)
                    .expect("Could not map the files from host to the guest runtime");
            }
        }
        #[cfg(debug_assertions)]
        {
            wasictx.inherit_stdio();
        }
        wasictx.build()
    }

    fn get_func_run(
        &self,
        instance: &Instance,
        store: &mut Store<LambdaState>,
    ) -> Result<TypedFunc<(&str,), (String,)>, LambdaError> {
        // Try the new export format first (just "run")
        if let Some(func_idx) = instance.get_export(&mut *store, None, "run") {
            return instance
                .get_typed_func::<(&str,), (String,)>(&mut *store, func_idx)
                .map_err(|e| LambdaError::FunctionRetrievError(e.to_string()));
        }

        // Fallback to old format (component:run/run)
        let interface_idx = instance
            .get_export(&mut *store, None, "component:run/run")
            .ok_or(LambdaError::FunctionInterfaceError)?;

        let func_idx = instance
            .get_export(&mut *store, Some(&interface_idx), "run")
            .ok_or(LambdaError::FunctionInterfaceRetrievError)?;

        instance
            .get_typed_func::<(&str,), (String,)>(&mut *store, func_idx)
            .map_err(|e| LambdaError::FunctionRetrievError(e.to_string()))
    }

    fn build_store(&self, engine: &Engine, wasi: WasiCtx) -> Store<LambdaState> {
        let resource = ResourceTable::new();
        let store_limits = StoreLimitsBuilder::new()
            .memory_size(self.memory_size)
            .build();

        let state = LambdaState {
            wasi_ctx: wasi,
            resource_table: resource,
            limiter: store_limits,
        };

        // Wrap it in a Store
        let mut store = Store::new(engine, state);
        store.limiter(|data| &mut data.limiter);
        store
    }

    fn gen_check_ip_closure(
        &self,
    ) -> Box<
        dyn Fn(SocketAddr, SocketAddrUse) -> Pin<Box<dyn Future<Output = bool> + Send + Sync>>
            + Send
            + Sync
            + 'static,
    > {
        let local_tap_ip = self.tap_ip.clone();
        Box::new(move |socket, socket_check| {
            Box::pin(async move {
                match socket_check {
                    SocketAddrUse::TcpBind | SocketAddrUse::UdpBind => match socket {
                        SocketAddr::V4(socket_v4) => {
                            local_tap_ip.map_or(false, |ip| socket_v4.ip().eq(&ip))
                        }
                        SocketAddr::V6(_) => false,
                    },
                    _ => true,
                }
            })
        })
    }

    pub async fn stop(&self) -> Result<(), LambdaError> {
        let engine = self.component.engine();
        if self.stop.load(Ordering::Relaxed) {
            return Err(LambdaError::FunctionNotRunning);
        }
        self.stop.store(true, Ordering::Relaxed);
        engine.increment_epoch();
        Ok(())
    }
}
