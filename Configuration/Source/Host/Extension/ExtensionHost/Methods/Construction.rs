//! # Host::Extension::ExtensionHost::Methods::Construction: host constructors
//!
//! ## Contract
//!
//! - Declares `New`, `WithConfig` and `WithRuntime`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod New;

pub mod WithConfig;

pub mod WithRuntime;
