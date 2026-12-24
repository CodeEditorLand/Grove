//! # WASM::Engine::ModuleLoader::Contract::Instance: instance and extracted info
//!
//! ## Contract
//!
//! - Declares `WASMInstance`, `ModuleInfo` and `Exports`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod Exports;

pub mod ModuleInfo;

pub mod WASMInstance;
