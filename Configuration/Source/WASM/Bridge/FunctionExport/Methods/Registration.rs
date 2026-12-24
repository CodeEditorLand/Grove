//! # WASM::Bridge::FunctionExport::Methods::Registration: function registry operations
//!
//! ## Contract
//!
//! - Declares `Clear`, `GetFunctionNames`, `GetFunctionStats`,
//!   `RegisterFromBridge`, `RegisterFunction`, `RegisterFunctions` and
//!   `UnregisterFunction`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Clear;

pub mod GetFunctionNames;

pub mod GetFunctionStats;

pub mod RegisterFromBridge;

pub mod RegisterFunction;

pub mod RegisterFunctions;

pub mod UnregisterFunction;
