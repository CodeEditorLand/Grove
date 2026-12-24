//! # VSCode::WindowSurface::OutputChannel::Control: channel visibility and disposal
//!
//! ## Contract
//!
//! - Declares `Clear`, `Dispose`, `Hide` and `Show`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Clear;

pub mod Dispose;

pub mod Hide;

pub mod Show;
