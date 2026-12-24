//! # Common::Error::GroveError::Constructors::Extension: extension error constructors
//!
//! ## Contract
//!
//! - Declares `CreateActivationFailed`, `CreateExtensionLoadFailed` and
//!   `CreateExtensionNotFound`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod CreateActivationFailed;

pub mod CreateExtensionLoadFailed;

pub mod CreateExtensionNotFound;
