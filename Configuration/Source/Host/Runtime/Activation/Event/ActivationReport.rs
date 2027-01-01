//! # Host::Runtime::Activation::Event::ActivationReport: the outcome of a batch activation
//!
//! ## Contract
//!
//! - `New::Fn() -> EventActivationReport`: returns an empty report.
//! - `IsComplete::Fn(&EventActivationReport) -> bool`: true when `failed` is
//!   empty.
//! - `Attempted::Fn(&EventActivationReport) -> usize`: `activated.len() +
//!   failed.len()`.
//! - `MUST` carry failures in `failed` so a half-failed batch cannot be read as
//!   complete.
//! - Refuses a dropped failure: every failed attempt is an entry in `failed`
//!   with its extension id and `anyhow::Error` (mechanism:
//!   `Failure::ActivationReportFailure` field).
//!
//! ## Limits
//!
//! - The report does not preserve ordering between `activated` and `failed`;
//!   each vector is ordered by attempt.
//! - Failure reasons stay `anyhow::Error` values; downcasting to
//!   `ActivationError` succeeds only when the producer stored one.
//! - Classification: boundary/mechanism payload (batch activation outcome), not
//!   a Container row. `ActivationReportFailure` holds `anyhow::Error`, which is
//!   not `Clone`, so a `Container` body cannot carry it without losing the
//!   downcast contract; child methods `New`/`Attempted`/ `IsComplete` are free
//!   functions over the body.

pub mod Attempted;

pub mod Failure;

pub mod IsComplete;

pub mod New;

/// The outcome of one activation pass: what activated, what did not.
#[derive(Debug, Default)]
pub struct EventActivationReport {
	/// Extensions that activated, in the order they were attempted
	pub activated: Vec<ActivationResult>,

	/// Extensions that did not activate, in the order they were attempted
	pub failed: Vec<Failure::ActivationReportFailure>,
}

use crate::Host::Runtime::Activation::Contract::Result::ActivationResult;
