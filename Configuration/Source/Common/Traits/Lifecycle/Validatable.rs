//! # Common::Traits::Lifecycle::Validatable: validation contract
//!
//! ## Contract
//!
//! - `Trait::validate(&self) -> anyhow::Result<()>`: validates the object,
//!   returning an error if invalid.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects that can be validated.
pub trait LifecycleValidatable {

	/// Validates the object, returning an error if invalid.
	fn validate(&self) -> anyhow::Result<()>;
}
