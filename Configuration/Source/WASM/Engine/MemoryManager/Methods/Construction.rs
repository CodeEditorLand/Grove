//! # WASM::Engine::MemoryManager::Methods::Construction: manager constructor
//!
//! ## Contract
//!
//! - Declares `New`: creates a manager with the given limits.
//! - `MUST NOT` define a constructor in this file; the child owns it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its constructor.

pub mod New;
