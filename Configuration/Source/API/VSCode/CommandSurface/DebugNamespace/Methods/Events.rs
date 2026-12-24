//! # VSCode::CommandSurface::DebugNamespace::Methods::Events: Events methods
//!
//! ## Contract
//!
//! - Declares the children `OnDidChangeActiveDebugSession`,
//!   `OnDidChangeActiveStackItem`, `OnDidChangeBreakpoints`,
//!   `OnDidReceiveDebugSessionCustomEvent`, `OnDidStartDebugSession`,
//!   `OnDidTerminateDebugSession`, `Subscribe`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod OnDidChangeActiveDebugSession;

pub mod OnDidChangeActiveStackItem;

pub mod OnDidChangeBreakpoints;

pub mod OnDidReceiveDebugSessionCustomEvent;

pub mod OnDidStartDebugSession;

pub mod OnDidTerminateDebugSession;

pub mod Subscribe;
