//! # WASM::Bridge::GuestMemory::Store::StoreInstance::New: borrow a pair
//!
//! ## Contract
//!
//! - `Struct::new(<Store>, <Instance>) -> Self`: borrows a store and an
//!   instance together for guest-memory access.
//!
//! ## Limits
//!
//! - No validation of the exports.

impl<'a, T: 'static> StoreStoreInstance<'a, T> {
	/// Borrow a store and an instance together for guest-memory access.
	pub fn new(store: &'a mut Store<T>, instance: &'a Instance) -> Self {
		Self { instance, store }
	}
}

use wasmtime::{Instance, Store};

use super::StoreStoreInstance;
