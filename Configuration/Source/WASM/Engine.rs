//! # WASM::Engine: the runtime, module loader and memory manager
//!
//! ## Contract
//!
//! - Declares the engine children: `MemoryManager`, `ModuleLoader` and
//!   `Runtime`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod MemoryManager;

pub mod ModuleLoader;

pub mod Runtime;
