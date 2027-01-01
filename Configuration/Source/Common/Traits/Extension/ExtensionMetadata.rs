//! # Common::Traits::Extension::ExtensionMetadata: extension manifest contract
//!
//! ## Contract
//!
//! - `ExtensionExtensionMetadata`: `Send + Sync` accessors for the
//!   `package.json` metadata fields.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Provides metadata from an extension's `package.json` manifest.
pub trait ExtensionExtensionMetadata: Send + Sync {
	/// Returns the extension name.
	fn name(&self) -> &str;

	/// Returns the extension publisher.
	fn publisher(&self) -> &str;

	/// Returns the extension version.
	fn version(&self) -> &str;

	/// Returns the extension description.
	fn description(&self) -> &str;

	/// Returns the main entry point path.
	fn main(&self) -> &str;

	/// Returns the activation events.
	fn ActivationEvents(&self) -> &[String];

	/// Returns the extension capabilities.
	fn capabilities(&self) -> &[String];

	/// Returns the extension dependencies.
	fn dependencies(&self) -> &[String];

	/// Returns the engine compatibility string.
	fn engine(&self) -> &str;
}
