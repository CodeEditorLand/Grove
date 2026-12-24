//! # Binary::Main::Entry::Contract: entry result and info types
//!
//! ## Contract
//!
//! - Declares `BuildResult`, `ExtensionInfo` and `ValidationResult`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod BuildResult;

pub mod ExtensionInfo;

pub mod ValidationResult;
