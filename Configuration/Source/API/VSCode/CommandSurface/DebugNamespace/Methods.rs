//! # VSCode::CommandSurface::DebugNamespace::Methods: DebugNamespace methods by category
//!
//! ## Contract
//!
//! - Declares the children `Breakpoints`, `Construction`, `Events`,
//!   `Registration`, `Sessions`, `State`, `Transport`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Breakpoints;

pub mod Construction;

pub mod Events;

pub mod Registration;

pub mod Sessions;

pub mod State;

pub mod Transport;
