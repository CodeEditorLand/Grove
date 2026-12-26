//! # VSCode::Contract::ProviderStore::InsertWithTrigger: insert with a trigger
//!
//! ## Contract
//!
//! - `Struct::insert_with_trigger(<ProviderType>, <Selector>, <Trigger>) ->
//!   u32`: allocates the next handle and inserts a record with a comma-joined
//!   trigger-character list.
//!
//! ## Limits
//!
//! - Does not detect counter wrap; an insert error is ignored.

impl Struct {

	/// Allocates the next handle and inserts a registration record with a
	/// comma-joined trigger-character list.
	pub fn insert_with_trigger(
		&self,

		provider_type:&str,

		selector:&str,

		trigger_characters:&str,
	) -> u32 {
		let Handle = self.next_handle.fetch_add(1, Ordering::Relaxed);

		let _ = self.entries.insert(
			u64::from(Handle),

			(
				provider_type.to_string(),

				selector.to_string(),

				trigger_characters.to_string(),
			),
		);

		Handle
	}
}

use std::sync::atomic::Ordering;

use super::Struct;
