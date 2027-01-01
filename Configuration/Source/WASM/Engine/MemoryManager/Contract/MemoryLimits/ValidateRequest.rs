//! # WASM::Engine::MemoryManager::Contract::MemoryLimits::ValidateRequest: Validate memory request
//!
//! ## Contract
//!
//! - Validate memory request.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ContractMemoryLimits {

	/// Validate memory request
	///
	/// # Errors
	///
	/// Returns an error when the usage plus request overflows `u64` or exceeds
	/// `MaxMemoryBytes`.
	pub fn ValidateRequest(
		&self,

		requested_bytes:u64,

		current_usage:u64,
	) -> Result<()> {
		// Usage and request are both caller-supplied, so their sum can
		// overflow. An overflowed sum would wrap to a small number and pass
		// the ceiling check below, so refuse it instead.
		let total = G!(Take_Some_Or(
			current_usage.checked_add(requested_bytes),

			total,

			{
				return Err(anyhow::anyhow!(
					"Memory request overflows: {} + {} bytes",

					current_usage,

					requested_bytes
				));
			}
		));

		if total > self.MaxMemoryBytes() {
			return Err(anyhow::anyhow!(
				"Memory request exceeds limit: {} + {} > {} bytes",

				current_usage,

				requested_bytes,

				self.MaxMemoryBytes()
			));
		}

		Ok(())
	}
}

use anyhow::Result;

use super::ContractMemoryLimits;
