//! # VSCode::Contract::ProviderStore::Insert: insert without a trigger
//!
//! ## Contract
//!
//! - `Struct::insert(<ProviderType>, <Selector>) -> u32`: allocates the next
//!   handle and inserts a record with no trigger characters.
//!
//! ## Limits
//!
//! - Delegates to `InsertWithTrigger::Struct::insert_with_trigger`.

impl ContractProviderStore {
	/// Allocates the next handle and inserts a registration record with no
	/// trigger characters.
	pub fn insert(&self, provider_type: &str, selector: &str) -> u32 {
		self.insert_with_trigger(provider_type, selector, "")
	}
}

use super::ContractProviderStore;
