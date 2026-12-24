//! # VSCode::ExtensionSurface::Environment::Methods::Transport: Transport methods
//!
//! ## Contract
//!
//! - Declares the children `Request`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Request;
