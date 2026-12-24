//! # Common::Traits::Error::GroveResult: trait-module result alias
//!
//! ## Contract
//!
//! - `Type<<T>>`: alias for `Result<T, GroveError>`.
//!
//! ## Limits
//!
//! - Alias only; `GroveError::Enum` owns the error variants.

/// Result type for Grove operations.
pub type Type<T> = Result<T, GroveError>;

use super::GroveError::Enum as GroveError;
