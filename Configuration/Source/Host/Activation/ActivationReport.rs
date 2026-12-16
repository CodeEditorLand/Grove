//! # Activation::ActivationReport: the outcome of a batch activation
//!
//! ## What this is
//!
//! Both halves of an activation batch: the extensions that activated, in the
//! order they were attempted, and the ones that did not, each with the typed
//! reason it was produced with.
//!
//! ## Why it exists
//!
//! `activate_all` used to log a failed extension and drop it from its return
//! value, so a host whose every guest trapped looked exactly like a host that
//! activated everything.
//!
//! ## What it refuses
//!
//! - A dropped failure: `failed` is part of the report, so a batch that
//!   half-failed cannot be read as a clean one.

use crate::Host::Activation::Result::ActivationResult;

pub mod Failure;

/// The outcome of one activation pass: what activated, what did not.
#[derive(Debug, Default)]
pub struct ActivationReport {
	/// Extensions that activated, in the order they were attempted
	pub activated:Vec<ActivationResult>,

	/// Extensions that did not activate, in the order they were attempted
	pub failed:Vec<Failure::Struct>,
}

impl ActivationReport {
	/// An empty report
	pub fn New() -> Self { Self::default() }

	/// Whether every attempted extension activated
	pub fn IsComplete(&self) -> bool { self.failed.is_empty() }

	/// How many extensions were attempted
	pub fn Attempted(&self) -> usize {
		self.activated.len() + self.failed.len()
	}
}
