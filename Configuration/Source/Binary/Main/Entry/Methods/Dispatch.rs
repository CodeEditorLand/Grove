//! # Binary::Main::Entry::Methods::Dispatch: mode dispatch
//!
//! ## Contract
//!
//! - Declares `Run`: dispatches on the CLI mode.
//! - `MUST NOT` define a method in this file; the child owns it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its method.

pub mod Run;
