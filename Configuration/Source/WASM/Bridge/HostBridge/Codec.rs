//! # WASM::Bridge::HostBridge::Codec: host function value marshalling
//!
//! ## Contract
//!
//! - Declares `SerializeToBytes`, `DeserializeFromBytes`, `MarshalArgs`,
//!   `MarshalArgsWithGuest`, `UnmarshalStringFromGuest` and `UnmarshalReturn`:
//!   convert between JSON, `Bytes` and `wasmtime::Val`.
//! - `MUST NOT` define a function in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its codec.

pub mod DeserializeFromBytes;

pub mod MarshalArgs;

pub mod MarshalArgsWithGuest;

pub mod SerializeToBytes;

pub mod UnmarshalReturn;

pub mod UnmarshalStringFromGuest;
