//! # WASM::Engine::Runtime::Methods::Accessors: engine and config accessors
//!
//! ## Contract
//!
//! - Declares `MemoryManager`, `config`, `engine` and `limits`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod MemoryManager;

pub mod Config;

pub mod Engine;

pub mod Limits;
