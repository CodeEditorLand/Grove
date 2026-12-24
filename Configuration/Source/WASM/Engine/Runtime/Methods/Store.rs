//! # WASM::Engine::Runtime::Methods::Store: store and linker construction
//!
//! ## Contract
//!
//! - Declares `CreateLinker` and `CreateStore`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CreateLinker;

pub mod CreateStore;
