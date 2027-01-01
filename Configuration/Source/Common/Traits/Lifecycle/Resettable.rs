//! # Common::Traits::Lifecycle::Resettable: reset contract
//!
//! ## Contract
//!
//! - `Trait::reset(&mut self) -> anyhow::Result<()>`: resets the object to its
//!   initial state.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects that can be reset to their initial state.
pub trait LifecycleResettable {

	/// Resets the object to its initial state.
	fn reset(&mut self) -> anyhow::Result<()>;
}
