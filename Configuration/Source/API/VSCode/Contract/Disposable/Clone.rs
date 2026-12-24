//! # VSCode::Contract::Disposable::Clone: share the callback
//!
//! ## Contract
//!
//! - `Clone::clone` shares the callback with the original, so disposing any
//!   clone disposes the registration once.
//!
//! ## Limits
//!
//! - Not a deep copy of the callback.

use super::Struct;

impl Clone for Struct {
	/// Cloning shares the callback, so disposing any clone disposes the
	/// registration once.
	fn clone(&self) -> Self { Self { callback:self.callback.clone() } }
}
