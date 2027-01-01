//! # Common::Error::ResultExt::Result: result extension impl
//!
//! ## Contract
//!
//! - Implements `ResultExt::ErrorResultExt` for `Result<T, E>` where `E:
//!   std::error::Error + Send + Sync + 'static`.
//!
//! ## Limits
//!
//! - Maps every error to `InternalError` with a captured backtrace.

impl<T, E> ErrorResultExt<T> for Result<T, E>
where
	E: std::error::Error + Send + Sync + 'static,
{
	fn MapGroveError(self, context: impl Into<String>) -> GroveResult<T> {
		self.map_err(|e| {
			GroveError::InternalError {
				backtrace: std::backtrace::Backtrace::capture()
					.to_string()
					.into(),
				reason: format!("{}: {}", context.into(), e),
			}
		})
	}
}

use super::ErrorResultExt;
use crate::Common::Error::{
	GroveError::ErrorGroveErrorEnum as GroveError,
	GroveResult::ErrorGroveResultType as GroveResult,
};
