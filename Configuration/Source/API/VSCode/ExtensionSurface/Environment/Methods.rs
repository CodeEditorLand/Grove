//! # VSCode::ExtensionSurface::Environment::Methods: Environment methods by category
//!
//! ## Contract
//!
//! - Declares the children `Capabilities`, `Clipboard`, `Construction`,
//!   `External`, `Identity`, `Platform`, `Transport`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Capabilities;

pub mod Clipboard;

pub mod Construction;

pub mod External;

pub mod Identity;

pub mod Platform;

pub mod Transport;
