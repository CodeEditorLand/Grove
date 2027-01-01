//! # Common::Traits::Operation::RetryableTrait: retry test helper
//!
//! ## Contract
//!
//! - `OperationRetryableTrait`: private helper implementing `Retryable` for the trait-module
//!   tests.
//!
//! ## Limits
//!
//! - Test helper only; has no state or behaviour of its own.

pub mod Retryable;

/// Helper struct for testing `Retryable`.
pub(crate) struct OperationRetryableTrait;
