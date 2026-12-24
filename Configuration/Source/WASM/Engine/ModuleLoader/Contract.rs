//! # WASM::Engine::ModuleLoader::Contract: loader value types
//!
//! ## Contract
//!
//! - Declares `Declaration`, `Instance`, `Module` and `Options`: the module,
//!   import, option and instance types of the loader.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its items.

pub mod Declaration;

pub mod Instance;

pub mod Module;

pub mod Options;
