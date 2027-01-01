//! # VSCode::Contract::ProviderStore::Remove: remove a registration
//!
//! ## Contract
//!
//! - `Struct::remove(<Handle>)`: removes the entry for the handle; a missing
//!   handle is a no-op.
//!
//! ## Limits
//!
//! - Does not reclaim the handle.

impl ContractProviderStore {

	/// Removes a registration by handle; a missing handle is a no-op.
	pub fn remove(&self, handle:u32) {
		self.entries.remove(&u64::from(handle));
	}
}

use super::ContractProviderStore;
