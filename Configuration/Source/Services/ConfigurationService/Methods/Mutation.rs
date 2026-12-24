//! # Services::ConfigurationService::Methods::Mutation: configuration writers
//!
//! ## Contract
//!
//! - Declares `Remove` and `Set`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Remove;

pub mod Set;
