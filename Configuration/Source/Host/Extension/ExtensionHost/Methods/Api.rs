//! # Host::Extension::ExtensionHost::Methods::Api: API bridge access
//!
//! ## Contract
//!
//! - Declares `APIBridge`, `CallAPI` and `Emit_Host_Events`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod APIBridge;

pub mod CallAPI;

pub mod Emit_Host_Events;
