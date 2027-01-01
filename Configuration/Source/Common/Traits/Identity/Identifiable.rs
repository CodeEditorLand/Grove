//! # Common::Traits::Identity::Identifiable: unique identifier contract
//!
//! ## Contract
//!
//! - `Trait::id(&self) -> &str`: returns the unique identifier.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects with a unique identifier.
pub trait IdentityIdentifiable {

	/// Returns the unique identifier.
	fn id(&self) -> &str;
}
