//! # Host::Extension::ExtensionManager::Methods: manager methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Accessors`, `Construction`, `Discovery`,
//!   `Lifecycle` and `Parsing`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Accessors;

pub mod Construction;

pub mod Discovery;

pub mod Lifecycle;

pub mod Parsing;
