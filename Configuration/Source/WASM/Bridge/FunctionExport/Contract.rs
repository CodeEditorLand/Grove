//! # WASM::Bridge::FunctionExport::Contract: registry, config and stats types
//!
//! ## Contract
//!
//! - Declares `ExportConfig`, `FunctionStats`, `HostFunctionRegistry` and
//!   `RegisteredHostFunction`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod ExportConfig;

pub mod FunctionStats;

pub mod HostFunctionRegistry;

pub mod RegisteredHostFunction;
