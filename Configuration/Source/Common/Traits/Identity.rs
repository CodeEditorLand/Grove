//! # Common::Traits::Identity: identification and versioning traits
//!
//! ## Contract
//!
//! - Declares `Identifiable`, `Named` and `Versioned`.
//! - `MUST NOT` define a trait in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its trait.

pub mod Identifiable;

pub mod Named;

pub mod Versioned;
