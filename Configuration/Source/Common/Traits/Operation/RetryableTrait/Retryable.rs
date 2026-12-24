//! # Common::Traits::Operation::RetryableTrait::Retryable: helper trait impl
//!
//! ## Contract
//!
//! - Implements `Retryable::Trait` for the private `RetryableTrait::Struct`
//!   helper.
//!
//! ## Limits
//!
//! - Empty impl; used only by tests.

use super::Struct;

use crate::Common::Traits::Operation::Retryable::Trait as Retryable;

impl Retryable for Struct {}
