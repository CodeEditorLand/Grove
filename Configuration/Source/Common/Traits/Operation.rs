//! # Common::Traits::Operation: serialization and retry traits
//!
//! ## Contract
//!
//! - Declares `Serializable` (with its blanket impl) and `Retryable`, plus the
//!   private `RetryableTrait` test helper.
//! - `MUST NOT` define a trait in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod Retryable;

pub mod RetryableTrait;

pub mod Serializable;
