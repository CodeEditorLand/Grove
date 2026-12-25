//! # Host::Extension::ExtensionHost::Methods: host methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Accessors`, `API`, `Construction`,
//!   `Events` and `Lifecycle`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Accessors;

pub mod API;

pub mod Construction;

pub mod Events;

pub mod Lifecycle;
