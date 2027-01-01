//! # Common::Traits::Operation::RetryableTrait::Retryable: helper trait impl
//!
//! ## Contract
//!
//! - Implements `Retryable::OperationRetryable` for the private `RetryableTrait::OperationRetryableTrait`
//!   helper.
//!
//! ## Limits
//!
//! - Empty impl; used only by tests.

impl Retryable for OperationRetryableTrait {}

use super::OperationRetryableTrait;

use crate::Common::Traits::Operation::Retryable::OperationRetryable as Retryable;
