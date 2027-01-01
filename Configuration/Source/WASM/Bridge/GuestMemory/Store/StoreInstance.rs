//! # WASM::Bridge::GuestMemory::Store::StoreInstance: store/instance pair
//!
//! ## Contract
//!
//! - `Struct<'a, T>`: holds a mutable store and the instance whose exports are
//!   resolved.
//! - `new(<Store>, <Instance>) -> Self`: borrows both together.
//!
//! ## Limits
//!
//! - Borrows both for `'a`; no ownership.

pub mod New;

/// A `Store` paired with the `Instance` whose exports the host is accessing.
pub struct StoreStoreInstance<'a, T: 'static> {
	/// Store owning the guest memory.
	pub(in crate::WASM::Bridge::GuestMemory) store: &'a mut Store<T>,

	/// Instance whose exports are resolved.
	pub(in crate::WASM::Bridge::GuestMemory) instance: &'a Instance,
}

use wasmtime::{Instance, Store};
