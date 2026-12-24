//! # Host::Extension::ExtensionManager::Methods::Accessors: manager accessors
//!
//! ## Contract
//!
//! - Declares `GetExtension`, `ListExtensions`, `ListExtensionsByState`,
//!   `Stats` and `WASMRuntime`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetExtension;

pub mod ListExtensions;

pub mod ListExtensionsByState;

pub mod Stats;

pub mod WASMRuntime;
