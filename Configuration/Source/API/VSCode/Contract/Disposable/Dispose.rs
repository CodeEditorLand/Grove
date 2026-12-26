//! # VSCode::Contract::Disposable::Dispose: run the callback at most once
//!
//! ## Contract
//!
//! - `Struct::dispose(self)`: runs the stored callback at most once across
//!   every clone: the slot is taken under a mutex before the callback runs.
//!
//! ## Limits
//!
//! - A handle without a callback is a no-op.

impl Struct {

	/// Dispose the resource, invoking the registered callback at most once
	/// across every clone.
	pub fn dispose(self) {
		let Some(Shared) = self.callback else {
			return;
		};

		let Callback = Shared.lock().ok().and_then(|mut Slot| Slot.take());

		if let Some(Callback) = Callback {
			Callback();
		}
	}
}

use super::Struct;
