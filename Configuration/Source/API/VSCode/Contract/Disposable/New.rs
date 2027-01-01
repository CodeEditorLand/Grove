//! # VSCode::Contract::Disposable::New: a no-op handle
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: builds a handle with no callback.
//!
//! ## Limits
//!
//! - Does nothing when disposed.

impl ContractDisposable {
	/// Create a no-op disposable.
	pub fn new() -> Self { Self { callback: None } }
}

use super::ContractDisposable;
