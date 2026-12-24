//! # Host::Configuration: host configuration and concurrency limits
//!
//! ## Contract
//!
//! - Declares the configuration children: `Config` and `Concurrency`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Concurrency;

pub mod Config;
