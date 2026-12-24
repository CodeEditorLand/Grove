//! # Binary::Main::Entry::Methods::Modes: binary modes
//!
//! ## Contract
//!
//! - Declares `RunService`, `RunStandalone` and `RunValidation`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod RunService;

pub mod RunStandalone;

pub mod RunValidation;
