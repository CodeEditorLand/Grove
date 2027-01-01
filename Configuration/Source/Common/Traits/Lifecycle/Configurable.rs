//! # Common::Traits::Lifecycle::Configurable: configuration contract
//!
//! ## Contract
//!
//! - `LifecycleConfigurable`: associated `Config` type plus `configure` and `config` accessors;
//!   `configure` returns `anyhow::Result<()>`.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects that can be configured.
pub trait LifecycleConfigurable {

	/// The configuration type.
	type Config;

	/// Configures the object with the given configuration.
	fn configure(&mut self, config:Self::Config) -> anyhow::Result<()>;

	/// Returns a reference to the current configuration.
	fn config(&self) -> &Self::Config;
}
