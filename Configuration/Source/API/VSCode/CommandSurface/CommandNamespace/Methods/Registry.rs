//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry: local registry helpers
//!
//! ## Contract
//!
//! - Declares `GetCommands`, `Insert`, `InsertHostCommand`, `Notify` and
//!   `UnregisterCommand`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetCommands;

pub mod Insert;

pub mod InsertHostCommand;

pub mod Notify;

pub mod UnregisterCommand;
