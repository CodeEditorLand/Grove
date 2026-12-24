//! # WASM::Bridge::FunctionExport::Methods: export methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Construction`, `Conversion`, `Export` and
//!   `Registration`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Conversion;

pub mod Export;

pub mod Registration;
