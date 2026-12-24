//! # WASM::Bridge: the host bridge, exports, events and guest memory
//!
//! ## Contract
//!
//! - Declares the bridge children: `EventDispatcher`, `FunctionExport`,
//!   `GuestMemory` and `HostBridge`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod EventDispatcher;

pub mod FunctionExport;

pub mod GuestMemory;

pub mod HostBridge;
