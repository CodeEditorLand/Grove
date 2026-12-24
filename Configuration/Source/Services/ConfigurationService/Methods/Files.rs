//! # Services::ConfigurationService::Methods::Files: file persistence
//!
//! ## Contract
//!
//! - Declares `LoadFromFile`, `LoadFromValue` and `SaveToFile`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod LoadFromFile;

pub mod LoadFromValue;

pub mod SaveToFile;
