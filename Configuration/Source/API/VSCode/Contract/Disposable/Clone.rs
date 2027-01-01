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

impl Clone for ContractDisposable {
	/// Cloning shares the callback, so disposing any clone disposes the
	/// registration once.
	fn clone(&self) -> Self { Self { callback: self.callback.clone() } }
}

use super::ContractDisposable;
