//! # WASM::Engine::Runtime::Contract: config, WASI and store types
//!
//! ## Contract
//!
//! - Declares `EpochTickMilliseconds`, `StoreData`, `WASMConfig`,
//!   `WasiCapabilities` and `WasiPreopenDir`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod EpochTickMilliseconds;

pub mod StoreData;

pub mod WASMConfig;

pub mod WasiCapabilities;

pub mod WasiPreopenDir;
