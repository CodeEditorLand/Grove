//! # WASM::Bridge::HostBridge::Contract::Signature: function signature types
//!
//! ## Contract
//!
//! - Declares `FunctionSignature`, `ParamType` and `ReturnType`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod FunctionSignature;

pub mod ParamType;

pub mod ReturnType;
