//! # VSCode::Contract::Disposable::Debug: debug formatting
//!
//! ## Contract
//!
//! - `Debug` prints `Disposable { has_callback }`.
//!
//! ## Limits
//!
//! - Does not invoke the callback.

impl std::fmt::Debug for ContractDisposable {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("Disposable")
			.field("has_callback", &self.callback.is_some())
			.finish()
	}
}

use super::ContractDisposable;
