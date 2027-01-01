//! # VSCode::Contract::ProviderStore::InsertWithTrigger: insert with a trigger
//!
//! ## Contract
//!
//! - `Struct::insert_with_trigger(<ProviderType>, <Selector>, <Trigger>) ->
//!   u32`: allocates the next handle that is not currently active and inserts a
//!   record with a comma-joined trigger-character list.
//!
//! ## Limits
//!
//! - The handle counter wraps; a wrapped handle that is still active is skipped
//!   and the existing record is left untouched. An allocator failure cannot be
//!   reported through the `u32` return and leaves the map unchanged.

impl ContractProviderStore {

	/// Allocates the next handle and inserts a registration record with a
	/// comma-joined trigger-character list.
	pub fn insert_with_trigger(
		&self,

		provider_type:&str,

		selector:&str,

		trigger_characters:&str,
	) -> u32 {
		loop {
			let Handle = self.next_handle.fetch_add(1, Ordering::Relaxed);

			let Record = (
				provider_type.to_string(),

				selector.to_string(),

				trigger_characters.to_string(),
			);

			match self.entries.update_or_insert(
				u64::from(Handle),

				Record,

				|_Key, _Existing, _Replacement| (),
			) {
				// A fresh handle was stored.
				Ok(None) => return Handle,

				// The counter wrapped onto a still-active handle: the closure
				// left the existing record untouched, so take the next handle.
				Ok(Some(())) => continue,

				// Allocator failure: the map is unchanged.
				Err(_) => return Handle,
			}
		}
	}
}

use std::sync::atomic::Ordering;

use super::ContractProviderStore;
