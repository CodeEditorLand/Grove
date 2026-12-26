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

		let First = Store.insert_with_trigger("completion", "rust", ",");

		assert_eq!(First, u32::MAX);

		let Second = Store.insert_with_trigger("hover", "rust", "");

		assert_eq!(Second, 1);

		let Existing = Store.entries.get_cloned(&0u64).unwrap();

		assert_eq!(Existing.0, "existing");

		let Wrapped = Store.entries.get_cloned(&1u64).unwrap();

		assert_eq!(Wrapped.0, "hover");

		assert_eq!(Store.len(), 3);
	}

	use std::sync::atomic::Ordering;

	use super::super::Struct as ProviderStore;
}
