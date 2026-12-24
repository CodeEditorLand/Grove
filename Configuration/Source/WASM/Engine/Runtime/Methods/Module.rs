//! # WASM::Engine::Runtime::Methods::Module: module compilation and validation
//!
//! ## Contract
//!
//! - Declares `CompileModule` and `ValidateModule`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CompileModule;

pub mod ValidateModule;
