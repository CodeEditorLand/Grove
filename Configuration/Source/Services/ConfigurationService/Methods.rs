//! # Services::ConfigurationService::Methods: service methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Accessors`, `Construction`, `Files`,
//!   `Mutation`, `Transport` and `Watchers`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Accessors;

pub mod Construction;

pub mod Files;

pub mod Mutation;

pub mod Transport;

pub mod Watchers;
