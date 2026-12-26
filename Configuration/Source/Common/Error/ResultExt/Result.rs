//! # Common::Error::ResultExt::Result: result extension impl
//!
//! ## Contract
//!
//! - Implements `ResultExt::Trait` for `Result<T, E>` where `E:
//!   std::error::Error + Send + Sync + 'static`.
//!
//! ## Limits
//!
//! - Maps every error to `InternalError` with a captured backtrace.

impl<T, E> Trait<T> for Result<T, E>
where
	E: std::error::Error + Send + Sync + 'static,

{

	fn MapGroveError(self, context:impl Into<String>) -> GroveResult<T> {
		self.map_err(|e| {
			GroveError::InternalError {
				backtrace:std::backtrace::Backtrace::capture()
					.to_string()
					.into(),
				reason:format!("{}: {}", context.into(), e),
			}
		})
	}
}

use super::Trait;

use crate::Common::Error::{
	GroveError::Enum as GroveError,
	GroveResult::Type as GroveResult,
};
