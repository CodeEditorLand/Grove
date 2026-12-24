//! # Host::Extension::ExtensionHost::Methods::Accessors: host accessors
//!
//! ## Contract
//!
//! - Declares `ActivationEngine`, `ExtensionManager`, `State`, `Stats`,
//!   `Transport` and `WASMRuntime`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod ActivationEngine;

pub mod ExtensionManager;

pub mod State;

pub mod Stats;

pub mod Transport;

pub mod WASMRuntime;
