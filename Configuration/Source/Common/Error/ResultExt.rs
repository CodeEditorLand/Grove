//! # Common::Error::ResultExt: result extension trait
//!
//! ## Contract
//!
//! - `Trait::MapGroveError(<Context>) -> GroveResult<T>`: wraps any
//!   `std::error::Error` as `InternalError` with a captured backtrace.
//!
//! ## Limits
//!
//! - Always maps to `InternalError` regardless of the source error type.

pub mod Result;

/// Result extension trait for error handling
pub trait ErrorResultExt<T> {
	/// Map error to GroveError
	fn MapGroveError(self, context: impl Into<String>) -> GroveResult<T>;
}

use super::GroveResult::ErrorGroveResultType as GroveResult;
