//! # Transport::Channel::WASMTransport::Contract: module, stats and error types
//!
//! ## Contract
//!
//! - Declares `FunctionCallStats`, `ModuleInstance`, `WASMModuleInfo` and
//!   `WASMTransportError`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod FunctionCallStats;

pub mod ModuleInstance;

pub mod WASMModuleInfo;

pub mod WASMTransportError;
