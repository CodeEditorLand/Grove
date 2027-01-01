//! # VSCode::Contract::Disposable::WithCallback: a handle with a callback
//!
//! ## Contract
//!
//! - `Struct::WithCallback(<Callback>) -> Self`: stores a boxed `FnOnce`
//!   callback in a shared slot.
//!
//! ## Limits
//!
//! - The callback runs at most once, on `dispose`.

impl ContractDisposable {
	/// Create a disposable with a callback invoked on `dispose()`.
	pub fn WithCallback(callback: Box<dyn FnOnce() + Send + Sync>) -> Self {
		Self { callback: Some(Arc::new(Mutex::new(Some(callback)))) }
	}
}

use std::sync::{Arc, Mutex};

use super::ContractDisposable;
