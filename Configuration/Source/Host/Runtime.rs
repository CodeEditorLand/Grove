//! # Host::Runtime: activation, lifecycle and the API bridge
//!
//! ## Contract
//!
//! - Declares the runtime children: `Activation`, `APIBridge` and `Lifecycle`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Activation;

pub mod APIBridge;

pub mod Lifecycle;
