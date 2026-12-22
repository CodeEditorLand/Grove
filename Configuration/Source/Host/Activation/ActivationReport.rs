//! # Host::Activation::ActivationReport: the outcome of a batch activation
//!
//! ## Contract
//!
//! - `ActivationReport::New() -> Self`: returns an empty report.
//! - `ActivationReport::IsComplete(&self) -> bool`: true when `failed` is
//!   empty.
//! - `ActivationReport::Attempted(&self) -> usize`: `activated.len() +
//!   failed.len()`.
//! - `MUST` carry failures in `failed` so a half-failed batch cannot be read as
//!   complete.
//! - Refuses a dropped failure: every failed attempt is an entry in `failed`
//!   with its extension id and `anyhow::Error` (mechanism: `Failure::Struct`
//!   field).
//!
//! ## Limits
//!
//! - The report does not preserve ordering between `activated` and `failed`;
//!   each vector is ordered by attempt.
//! - Failure reasons stay `anyhow::Error` values; downcasting to
//!   `ActivationError` succeeds only when the producer stored one.

use crate::Host::Activation::Result::ActivationResult;

pub mod Failure {
	//! # Host::Activation::ActivationReport::Failure: one failed extension
	//!
	//! ## Contract
	//!
	//! - Holds the extension id and the `anyhow::Error` reason it failed with.
	//! - `MUST` keep the error unflattened so a reporter can downcast it to
	//!   `ActivationError`.
	//!
	//! ## Limits
	//!
	//! - Downcasting succeeds only when the producer stored an
	//!   `ActivationError`; a string-formatted reason does not downcast.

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
