//! # Binary::Main::Entry::Methods::Validation: validation and build helpers
//!
//! ## Contract
//!
//! - Declares `BuildWASMModule`, `ListExtensions` and `ValidateExtension`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod BuildWASMModule;

pub mod ListExtensions;

pub mod ValidateExtension;
