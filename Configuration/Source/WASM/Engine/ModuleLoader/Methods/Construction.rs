//! # WASM::Engine::ModuleLoader::Methods::Construction: loader constructor
//!
//! ## Contract
//!
//! - Declares `New`: creates an empty loader over a runtime and config.
//! - `MUST NOT` define a constructor in this file; the child owns it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its constructor.

pub mod New;
