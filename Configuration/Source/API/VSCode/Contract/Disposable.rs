//! # VSCode::Contract::Disposable: the handle that undoes a registration
//!
//! ## Contract
//!
//! - `Struct::new() -> Self` and `Default`: build a handle with no callback.
//! - `Struct::WithCallback(<Callback>) -> Self`: stores a boxed `FnOnce`
//!   callback in a shared slot.
//! - `Struct::dispose(self)`: runs the stored callback at most once across
//!   every clone: the slot is taken under a mutex before the callback runs.
//! - `Clone`: shares the callback with the original, so disposing any clone
//!   disposes the registration once.
//! - `MUST NOT` run the callback more than once: `dispose` takes the callback
//!   out of the shared slot (`Option::take`) before invoking it.
//!
//! ## Limits
//!
//! - Does not run the callback on drop; a handle dropped without `dispose`
//!   leaves its registration in place.

pub mod Clone;

pub mod Debug;

pub mod Default;

pub mod Dispose;

pub mod New;

pub mod WithCallback;

/// Disposable resource handle.
///
/// Returned by all `register_*_provider` methods. Calling `dispose()` removes
/// the provider registration from the `LanguageNamespace` store.
pub struct ContractDisposable {

	/// The callback invoked on `dispose`, shared with every clone; `None` for
	/// a no-op handle.
	pub(super) callback:
		Option<Arc<Mutex<Option<Box<dyn FnOnce() + Send + Sync>>>>>,
}

use std::sync::{Arc, Mutex};
