//! # VSCode::Disposable: the handle that undoes a registration
//!
//! ## Contract
//!
//! - `Disposable::new() -> Self` and `Default`: build a handle with no
//!   callback.
//! - `WithCallback(<Callback>) -> Self`: stores a boxed `FnOnce` callback in a
//!   shared slot.
//! - `dispose(self)`: runs the stored callback at most once across every
//!   clone: the slot is taken under a mutex before the callback runs.
//! - `Clone`: shares the callback with the original, so disposing any clone
//!   disposes the registration once.
//! - `MUST NOT` run the callback more than once: `dispose` takes the callback
//!   out of the shared slot (`Option::take`) before invoking it.
//!
//! ## Limits
//!
//! - Does not run the callback on drop; a handle dropped without `dispose`
//!   leaves its registration in place.

use std::sync::{Arc, Mutex};

/// Disposable resource handle.
///
/// Returned by all `register_*_provider` methods. Calling `dispose()` removes
/// the provider registration from the `LanguageNamespace` store.
pub struct Disposable {
	/// The callback invoked on `dispose`, shared with every clone; `None` for
	/// a no-op handle.
	callback:Option<Arc<Mutex<Option<Box<dyn FnOnce() + Send + Sync>>>>>,
}

impl std::fmt::Debug for Disposable {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("Disposable")
			.field("has_callback", &self.callback.is_some())
			.finish()
	}
}

impl Clone for Disposable {
	/// Cloning shares the callback, so disposing any clone disposes the
	/// registration once.
	fn clone(&self) -> Self { Self { callback:self.callback.clone() } }
}

impl Disposable {
	/// Create a no-op disposable.
	pub fn new() -> Self { Self { callback:None } }

	/// Create a disposable with a callback invoked on `dispose()`.
	pub fn WithCallback(callback:Box<dyn FnOnce() + Send + Sync>) -> Self {
		Self {
			callback:Some(Arc::new(Mutex::new(Some(callback)))),
		}
	}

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

impl Default for Disposable {
	fn default() -> Self { Self::new() }
}
