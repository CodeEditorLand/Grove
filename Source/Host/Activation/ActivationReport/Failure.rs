//! # ActivationReport::Failure: one extension that did not activate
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

#[derive(Debug)]
pub struct Failure {
	/// The extension that failed
	pub extension_id:String,

	/// The typed reason, downcastable to `ActivationError`
	pub error:Error,
}
