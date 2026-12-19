//! # VSCode::Disposable: the handle that undoes a registration
//!
//! ## Contract
//!
//! - `Disposable::new() -> Self` and `Default`: build a handle with no
//!   callback.
//! - `WithCallback(<Callback>) -> Self`: stores a boxed `FnOnce` callback.
//! - `dispose(self)`: consumes the handle and runs the stored callback at most
//!   once.
//! - `Clone`: produces a no-op copy without the callback; the original keeps
//!   it.
//! - `MUST NOT` run the callback more than once: `dispose` takes `self` and
//!   `callback.take()`.
//!
//! ## Limits
//!
//! - Does not run the callback on drop; a handle dropped without `dispose`
//!   leaves its registration in place.
//! - A clone cannot dispose the original's registration.

/// Disposable resource handle.
///
/// Returned by all `register_*_provider` methods. Calling `dispose()` removes
/// the provider registration from the `LanguageNamespace` store.
pub struct Disposable {
	/// The callback invoked on `dispose`; `None` for a no-op handle.
	callback:Option<Box<dyn FnOnce() + Send + Sync>>,
}

impl std::fmt::Debug for Disposable {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("Disposable")
			.field("has_callback", &self.callback.is_some())
			.finish()
	}
}

impl Clone for Disposable {
	/// Cloning a Disposable produces a no-op copy.
	/// The original disposable retains the callback.
	fn clone(&self) -> Self { Self { callback:None } }
}

impl Disposable {
	/// Create a no-op disposable.
	pub fn new() -> Self { Self { callback:None } }

	/// Create a disposable with a callback invoked on `dispose()`.
	pub fn WithCallback(callback:Box<dyn FnOnce() + Send + Sync>) -> Self {
		Self { callback:Some(callback) }
	}

	/// Dispose the resource, invoking the registered callback if present.
	pub fn dispose(mut self) {
		match self.callback.take() {
			Some(Callback) => {
				Callback();
			},

			None => {},
		}
	}
}

impl Default for Disposable {
	fn default() -> Self { Self::new() }
}
