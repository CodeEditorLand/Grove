//! # WASM::Bridge::HostBridge::Methods::Registration: host function registry
//!
//! ## Contract
//!
//! - Declares `Clear`, `GetHostFunctions`, `RegisterAsyncHostFunction`,
//!   `RegisterHostFunction`, `SnapshotSyncFunctions` and
//!   `UnregisterHostFunction`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Clear;

pub mod GetHostFunctions;

pub mod RegisterAsyncHostFunction;

pub mod RegisterHostFunction;

pub mod SnapshotSyncFunctions;

pub mod UnregisterHostFunction;
