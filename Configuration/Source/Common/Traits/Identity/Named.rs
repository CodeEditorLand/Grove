//! # Common::Traits::Identity::Named: name contract
//!
//! ## Contract
//!
//! - `Trait::name(&self) -> &str`: returns the name.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects with a name.
pub trait Trait {

	/// Returns the name.
	fn name(&self) -> &str;
}
