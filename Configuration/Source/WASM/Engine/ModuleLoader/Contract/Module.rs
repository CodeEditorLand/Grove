//! # WASM::Engine::ModuleLoader::Contract::Module: module metadata and handles
//!
//! ## Contract
//!
//! - Declares `WASMModule`, `ModuleSourceType` and `CompiledModule`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod CompiledModule;

pub mod ModuleSourceType;

pub mod WASMModule;
