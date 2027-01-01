//! # Common::Traits::Lifecycle::Disposable: cleanup contract
//!
//! ## Contract
//!
//! - `Trait::dispose(&mut self) -> anyhow::Result<()>`: releases resources.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects that require cleanup when disposed.
pub trait LifecycleDisposableTrait {

	/// Disposes of the object, releasing resources.
	fn dispose(&mut self) -> anyhow::Result<()>;
}
