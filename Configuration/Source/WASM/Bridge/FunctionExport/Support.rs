//! # WASM::Bridge::FunctionExport::Support: JSON ABI conversion helpers
//!
//! ## Contract
//!
//! - Declares `JsonToI32`, `JsonToI64` and `JsonToF64`: convert JSON numbers
//!   and booleans to the WASM scalar types.
//! - `MUST NOT` define a function in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub mod JsonToF64;

pub mod JsonToI32;

pub mod JsonToI64;
