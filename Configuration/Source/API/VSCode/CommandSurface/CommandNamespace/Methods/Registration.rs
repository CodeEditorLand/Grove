//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration: command registration
//!
//! ## Contract
//!
//! - Declares `RegisterCommand`, `RegisterHostCommand`,
//!   `RegisterHostTextEditorCommand` and `RegisterTextEditorCommand`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod RegisterCommand;

pub mod RegisterHostCommand;

pub mod RegisterHostTextEditorCommand;

pub mod RegisterTextEditorCommand;
