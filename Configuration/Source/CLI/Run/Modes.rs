//! # CLI::Run::Modes: the verb modes
//!
//! ## Contract
//!
//! - Declares `KeepRunning`, `RunBuild`, `RunList`, `RunService`,
//!   `RunStandalone` and `RunValidation`.
//! - `MUST NOT` define a function in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its mode.

pub mod KeepRunning;

pub mod RunBuild;

pub mod RunList;

pub mod RunService;

pub mod RunStandalone;

pub mod RunValidation;
