//! # WASM::Bridge::HostBridge::Methods::Callback: async callback bookkeeping
//!
//! ## Contract
//!
//! - Declares `AwaitResponse`, `CreateAsyncCallback` and `GetCallback`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod AwaitResponse;

pub mod CreateAsyncCallback;

pub mod GetCallback;
