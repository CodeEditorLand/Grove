//! # Binary::Main::Entry::Methods::Transport: transport creation and shutdown
//!
//! ## Contract
//!
//! - Declares `CreateTransport` and `WaitForShutdown`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CreateTransport;

pub mod WaitForShutdown;
