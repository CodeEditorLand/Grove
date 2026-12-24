//! # Host::Extension: extension host and extension manager
//!
//! ## Contract
//!
//! - Declares the extension children: `ExtensionHost` and `ExtensionManager`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod ExtensionHost;

pub mod ExtensionManager;
