//! # Host::Runtime::Activation::Event::ActivationReport: the outcome of a batch activation
//!
//! ## Contract
//!
//! - `Struct::New() -> Self`: returns an empty report.
//! - `Struct::IsComplete(&self) -> bool`: true when `failed` is empty.
//! - `Struct::Attempted(&self) -> usize`: `activated.len() + failed.len()`.
//! - `MUST` carry failures in `failed` so a half-failed batch cannot be read as
//!   complete.
//! - Refuses a dropped failure: every failed attempt is an entry in `failed`
//!   with its extension id and `anyhow::Error` (mechanism: `Failure::ActivationReportFailure`
//!   field).
//!
//! ## Limits
//!
//! - The report does not preserve ordering between `activated` and `failed`;
//!   each vector is ordered by attempt.
//! - Failure reasons stay `anyhow::Error` values; downcasting to
//!   `ActivationError` succeeds only when the producer stored one.

pub mod Attempted;

pub mod Failure;

pub mod IsComplete;

pub mod New;

/// The outcome of one activation pass: what activated, what did not.
#[derive(Debug, Default)]
pub struct EventActivationReport {
	/// Extensions that activated, in the order they were attempted
	pub activated:Vec<ActivationResult>,

	/// Extensions that did not activate, in the order they were attempted
	pub failed:Vec<Failure::ActivationReportFailure>,
}

use crate::Host::Runtime::Activation::Contract::Result::ActivationResult;
