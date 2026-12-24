//! # WASM::Bridge::HostBridge::Methods::Invocation: host function calls and messaging
//!
//! ## Contract
//!
//! - Declares `CallHostFunction`, `ReceiveFromWASM`, `ReceiveToWASM`,
//!   `SendFromWASM` and `SendToWASM`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CallHostFunction;

pub mod ReceiveFromWASM;

pub mod ReceiveToWASM;

pub mod SendFromWASM;

pub mod SendToWASM;
