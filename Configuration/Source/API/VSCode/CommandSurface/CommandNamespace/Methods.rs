//! # VSCode::CommandSurface::CommandNamespace::Methods: methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Construction`, `Execution`,
//!   `Registration` and `Registry`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Execution;

pub mod Registration;

pub mod Registry;
