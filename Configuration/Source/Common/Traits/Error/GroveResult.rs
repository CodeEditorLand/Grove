//! # Common::Traits::Error::GroveResult: trait-module result alias
//!
//! ## Contract
//!
//! - `Type<<T>>`: alias for `Result<T, GroveError>`.
//!
//! ## Limits
//!
//! - Alias only; `GroveError::ErrorGroveErrorEnumType` owns the error variants.

/// Result type for Grove operations.
pub type ErrorGroveResultTypeType<T> = Result<T, GroveError>;

use super::GroveError::ErrorGroveErrorEnumType as GroveError;
