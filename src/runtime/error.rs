use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum LambdaError {
    #[error("Wasm memory function error")]
    MemoryFunctionError,
    #[error("Wasm WIT interface not found")]
    FunctionInterfaceError,
    #[error("Wasm function interface not found")]
    FunctionInterfaceRetrievError,
    #[error("Wasm function not found due to `{0}`")]
    FunctionRetrievError(String),
    #[error("Wasm function exec error")]
    FunctionExecError,
    #[error("Wasm module not found")]
    ModuleNotFound,
    #[error("Wasm instance build error: `{0}`")]
    InstanceBuilderError(String),
    #[error("Wasm function was forced to stop")]
    ForceStop,
    #[error("Wasm could not build the Engine")]
    EngineBuildError,
    #[error("Arguments size > wasm module memory")]
    ArgsOutOfMemory,
    #[error("The module is not running")]
    FunctionNotRunning,
    #[error("Wasi was not able add async capabilities to the linker due to `{0}`")]
    WasiAsyncLinkerError(String),
    #[error("Allocate at least 2Mb of memory")]
    NotEnoughtMemory,
}

#[derive(Error, Debug, PartialEq)]
pub enum RuntimeError {
    #[error("RuntimeError: Could not initialize the engine")]
    EngineInitError,
    #[error("RuntimeError: Could not initialize the Module due to byte code errors")]
    ComponentBuildError,
    #[error("RuntimeError: Module already registered")]
    ModuleAlreadyReg,
    #[error("RuntimeError: Lambda function failed to execute")]
    LambdaFailedExec,
    #[error("RuntimeError: This module is not registered")]
    ComponentNotFound,
    #[error("RuntimeError: The max allocation of functions was reached")]
    MaxFunctionDeplaymentReached,
    #[error("RuntimeError: Was not able to init the function due to `{0}`")]
    FunctionInitError(String),
    #[error("RuntimeError: This functions is already initialized")]
    FunctionAlreadyInitialized,
    #[error("RuntimeError: Function was not able to execute due to `{0}`")]
    FunctionExecError(String),
    #[error("RuntimeError: Function was not able to stop due to `{0}`")]
    FunctionStopError(String),
    #[error("RuntimeError: The selected module was not registered")]
    ModuleNotRegistered,
    #[error("RuntimeError: The selected function was not registered")]
    FunctionNotRegistered,
}
