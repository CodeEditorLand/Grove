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

pub mod Failure {
	//! # ActivationReport::Struct: one extension that did not activate
	//!
	//! ## What this is
	//!
	//! The extension id and the typed reason it failed, kept together.
	//!
	//! ## What it refuses
	//!
	//! - A flattened reason: the error stays an `anyhow::Error`, so it can be
	//!   downcast to `ActivationError` by whoever reports it.

	use anyhow::Error;

	/// One extension that failed to activate, with the typed reason it failed.
	#[derive(Debug)]
	pub struct Struct {
		/// The extension that failed
		pub extension_id:String,

		/// The typed reason, downcastable to `ActivationError`
		pub error:Error,
	}
}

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
