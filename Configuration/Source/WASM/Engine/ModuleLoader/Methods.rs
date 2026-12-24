//! # WASM::Engine::ModuleLoader::Methods: loader methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Construction`, `Instantiation`,
//!   `Loading`, `Metadata` and `Runtime`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Instantiation;

pub mod Loading;

pub mod Metadata;

pub mod Runtime;
