//! # Common::Traits::Lifecycle::ContextClone: context clone contract
//!
//! ## Contract
//!
//! - `Trait::CloneWithContext(&self, context) -> anyhow::Result<Self>`: clones
//!   the object with additional context data.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects that can be cloned with additional context.
pub trait LifecycleContextClone {
	/// Clones the object with additional context data.
	fn CloneWithContext(
		&self,

		context: &serde_json::Value,
	) -> anyhow::Result<Self>
	where
		Self: Sized;
}
