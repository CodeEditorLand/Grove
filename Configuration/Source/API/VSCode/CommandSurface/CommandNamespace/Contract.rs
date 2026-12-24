//! # VSCode::CommandSurface::CommandNamespace::Contract: command handle and callback
//!
//! ## Contract
//!
//! - Declares `Command` and `CommandCallback`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod Command;

pub mod CommandCallback;
