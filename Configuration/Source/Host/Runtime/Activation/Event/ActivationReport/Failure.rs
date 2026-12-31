//! # Host::Runtime::Activation::Event::ActivationReport::Failure: one failed extension
//!
//! ## Contract
//!
//! - Holds the extension id and the `anyhow::Error` reason it failed with.
//! - `MUST` keep the error unflattened so a reporter can downcast it to
//!   `ActivationError`.
//!
//! ## Limits
//!
//! - Downcasting succeeds only when the producer stored an `ActivationError`; a
//!   string-formatted reason does not downcast.

/// One extension that failed to activate, with the typed reason it failed.
#[derive(Debug)]
pub struct ActivationReportFailure {
	/// The extension that failed
	pub extension_id:String,

	/// The typed reason, downcastable to `ActivationError`
	pub error:Error,
}

use anyhow::Error;
