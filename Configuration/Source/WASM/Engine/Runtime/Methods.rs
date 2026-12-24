//! # WASM::Engine::Runtime::Methods: runtime methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Accessors`, `Construction`, `Instances`,
//!   `Module` and `Store`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Accessors;

pub mod Construction;

pub mod Instances;

pub mod Module;

pub mod Store;
