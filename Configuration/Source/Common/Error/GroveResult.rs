//! # Common::Error::GroveResult: Grove result alias
//!
//! ## Contract
//!
//! - `Type<<T>>`: alias for `Result<T, GroveError>`.
//!
//! ## Limits
//!
//! - Alias only; `GroveError::ErrorGroveErrorEnum` owns the error variants.

/// Grove result type alias
pub type ErrorGroveResultType<T> = Result<T, GroveError>;

use super::GroveError::ErrorGroveErrorEnum as GroveError;
