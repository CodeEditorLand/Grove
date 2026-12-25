//! # WASM::Bridge::FunctionExport::Support: JSON ABI conversion helpers
//!
//! ## Contract
//!
//! - Declares `JSONToI32`, `JSONToI64` and `JSONToF64`: convert JSON numbers
//!   and booleans to the WASM scalar types.
//! - `MUST NOT` define a function in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub mod JSONToF64;

pub mod JSONToI32;

pub mod JSONToI64;
