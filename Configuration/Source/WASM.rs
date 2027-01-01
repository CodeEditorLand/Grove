//! # WASM: WebAssembly runtime support
//!
//! ## Contract
//!
//! - Declares the category modules `Bridge` (`EventDispatcher`,
//!   `FunctionExport`, `GuestMemory`, `HostBridge`), `Engine` (`MemoryManager`,
//!   `ModuleLoader`, `Runtime`) and `Limit` (`DefaultMemoryLimitMB`,
//!   `DefaultMaxExecutionTimeMilliseconds`, `DefaultTableSize`), plus
//!   `WASMStats` and `InitWASMRuntime`.
//! - `Limit::DefaultMemoryLimitMB::Const: u64 = 512`,
//!   `Limit::DefaultMaxExecutionTimeMilliseconds::Const: u64 = 30000` and
//!   `Limit::DefaultTableSize::Const: u32 = 1024`: the default runtime limits.
//! - `WASMStats::WASMWASMStats`: counts of loaded modules, active instances, total
//!   memory, total execution time and function calls; `Default` starts every
//!   field at zero.
//! - `InitWASMRuntime::Fn() -> Result<Engine::Runtime::WASMRuntime>`: async;
//!   creates a runtime with `WASMConfig::default()`.
//! - Refuses runtime creation when `WASMRuntime::new` fails (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not load or execute modules itself; the child modules own loading,
//!   memory limits, host bridging and execution.

pub mod Bridge;

pub mod Engine;

pub mod InitWASMRuntime;

pub mod Limit;

pub mod WASMStats;

#[cfg(test)]
mod Test;
