//! # VSCode::Contract::ProviderStore::Len: count registrations
//!
//! ## Contract
//!
//! - `Struct::len() -> usize`: counts the stored registrations by scanning the
//!   map.
//!
//! ## Limits
//!
//! - Scans the whole map; it is not an O(1) counter.

impl ContractProviderStore {

	/// Returns the number of active registrations.
	pub fn len(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.entries.scan::<u64, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}

use super::ContractProviderStore;
