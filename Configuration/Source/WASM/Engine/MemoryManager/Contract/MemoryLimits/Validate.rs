//! # WASM::Engine::MemoryManager::Contract::MemoryLimits::Validate: Reject a limit set that cannot be honoured as configured
//!
//! ## Contract
//!
//! - Reject a limit set that cannot be honoured as configured.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use super::Struct;

impl Struct {
	/// Reject a limit set that cannot be honoured as configured.
	///
	/// The only internal contradiction a caller can express here is an
	/// initial allocation larger than the ceiling it is drawn from; refusing
	/// it at construction keeps the policy honest instead of clamping it
	/// silently.
	///
	/// # Errors
	///
	/// Returns an error when `initial_memory_mb` exceeds `max_memory_mb`.
	pub fn validate(&self) -> Result<()> {
		if self.initial_memory_mb > self.max_memory_mb {
			return Err(anyhow::anyhow!(
				"initial_memory_mb ({}) exceeds max_memory_mb ({})",
				self.initial_memory_mb,
				self.max_memory_mb
			));
		}

		Ok(())
	}

	/// Validate memory request
	///
	/// # Errors
	///
}
