//! # VSCode::Contract::ProviderStore::Test: provider handle allocation tests
//!
//! ## Contract
//!
//! - Asserts a wrapped handle counter skips handles that are still active and
//!   leaves their records untouched.
//!
//! ## Limits
//!
//! - Does not exercise allocator failure.

#[cfg(test)]
mod Test {
	/// Asserts handle 0 stays intact when the counter wraps onto it.
	#[test]
	fn insert_skips_an_active_handle_after_counter_wrap() {
		let Store = ProviderStore::default();

		assert!(
			Store
				.entries
				.insert(
					0u64,

					("existing".to_string(), "rust".to_string(), String::new(),),
				)
				.is_ok()
		);

		Store.next_handle.store(u32::MAX, Ordering::Relaxed);

		assert_eq!(
			Store.insert_with_trigger("completion", "rust", ","),

			u32::MAX
		);

		assert_eq!(Store.insert_with_trigger("hover", "rust", ""), 1);

		assert_eq!(Store.entries.get_cloned(&0u64).unwrap().0, "existing");

		assert_eq!(Store.entries.get_cloned(&1u64).unwrap().0, "hover");

		assert_eq!(Store.len(), 3);
	}

	use std::sync::atomic::Ordering;

	use super::super::ContractProviderStore as ProviderStore;
}
