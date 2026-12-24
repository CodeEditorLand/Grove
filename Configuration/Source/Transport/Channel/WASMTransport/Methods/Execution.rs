//! # Transport::Channel::WASMTransport::Methods::Execution: module load and call
//!
//! ## Contract
//!
//! - Declares `CallWASMFunction` and `LoadModule`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CallWASMFunction;

pub mod LoadModule;
