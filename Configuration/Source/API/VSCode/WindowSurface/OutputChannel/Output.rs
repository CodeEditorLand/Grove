//! # VSCode::WindowSurface::OutputChannel::Output: channel output methods
//!
//! ## Contract
//!
//! - Declares `Append`, `AppendLine` and `Notify`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Append;

pub mod AppendLine;

pub mod Notify;
