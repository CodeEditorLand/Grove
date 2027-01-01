//! # Host::Configuration::Config::ActivationConcurrency: the activation permit count
//!
//! ## Contract
//!
//! - `Struct::ActivationConcurrency(&self) -> usize`: clamps `max_extensions`
//!   to `1..=MaxConcurrentActivations`.
//! - `MUST` keep the result within `1..=MaxConcurrentActivations` so the permit
//!   pool is never unusable and never over-advertised.
//!
//! ## Limits
//!
//! - A zero is raised to one; a value above the ceiling is capped.

impl ConfigurationConfiguration {

	/// Number of guest activations this host may run at once
	///
	/// `max_extensions` is the capacity the manager keeps loaded; it is clamped
	/// to [`MaxConcurrentActivations`] because every concurrently activating
	/// guest occupies one blocking thread, and a host configured above that
	/// ceiling would be advertising a pool it does not have. A zero is raised
	/// to one so the permit pool is never unusable.
	pub fn ActivationConcurrency(&self) -> usize {
		self.max_extensions.clamp(1, MaxConcurrentActivations)
	}
}

use super::ConfigurationConfiguration;

use crate::Host::Configuration::Concurrency::MaxConcurrentActivations;
