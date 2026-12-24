//! # Common::Traits::Extension: extension metadata traits
//!
//! ## Contract
//!
//! - Declares `ExtensionContext` and `ExtensionMetadata`: the shared accessor
//!   contracts for extension context and manifest metadata.
//! - `MUST NOT` define a trait in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its trait.

pub mod ExtensionContext;

pub mod ExtensionMetadata;
