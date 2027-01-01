//! # Common::Traits::Extension::ExtensionContext: extension context contract
//!
//! ## Contract
//!
//! - `ExtensionExtensionContext`: `Send + Sync` accessors for the extension ID, version, publisher,
//!   display name, description and development-mode flag.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Provides extension-specific context information.
pub trait ExtensionExtensionContext: Send + Sync {

	/// Returns the extension ID.
	fn ExtensionID(&self) -> &str;

	/// Returns the extension version.
	fn version(&self) -> &str;

	/// Returns the extension publisher.
	fn publisher(&self) -> &str;

	/// Returns the extension display name.
	fn DisplayName(&self) -> &str;

	/// Returns the extension description.
	fn description(&self) -> &str;

	/// Returns `true` if the extension is in development mode.
	fn IsDevelopment(&self) -> bool;
}
