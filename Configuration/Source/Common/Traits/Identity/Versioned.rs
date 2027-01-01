//! # Common::Traits::Identity::Versioned: version compatibility contract
//!
//! ## Contract
//!
//! - `Trait::version(&self) -> &str` and `Trait::IsCompatibleWith(&self,
//!   other_version)`.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects with version information.
pub trait IdentityVersioned {
	/// Returns the version string.
	fn version(&self) -> &str;

	/// Returns `true` if this version is compatible with the given version.
	fn IsCompatibleWith(&self, other_version: &str) -> bool;
}
