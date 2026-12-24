//! # WASM::Engine::ModuleLoader::Contract::Options: load options and caps
//!
//! ## Contract
//!
//! - Declares `ModuleLoadOptions` and `MaxOptionRuntimes`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod MaxOptionRuntimes;

pub mod ModuleLoadOptions;
