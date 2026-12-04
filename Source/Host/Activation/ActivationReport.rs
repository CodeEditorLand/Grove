//! The outcome of activating a batch of extensions
//!
//! `activate_all` used to log a failed extension and drop it from its return
//! value, so a host whose every guest trapped looked exactly like a host that
//! activated everything. The report keeps both halves, and each failure keeps
//! the typed reason it was produced with.

use crate::Host::ActivationResult;

/// One extension that did not activate, with the reason still typed
#[derive(Debug)]
pub struct ActivationFailure {
	/// The extension that failed
	pub extension_id:String,

	/// The typed reason, downcastable to `ActivationError`
	pub error:anyhow::Error,
}

/// The outcome of activating every loaded extension
#[derive(Debug, Default)]
pub struct ActivationReport {
	/// Extensions that activated, in the order they were attempted
	pub activated:Vec<ActivationResult>,

	/// Extensions that did not activate, in the order they were attempted
	pub failed:Vec<ActivationFailure>,
}

impl ActivationReport {
	/// An empty report
	pub fn new() -> Self { Self::default() }

	/// Whether every attempted extension activated
	pub fn is_complete(&self) -> bool { self.failed.is_empty() }

	/// How many extensions were attempted
	pub fn attempted(&self) -> usize {
		self.activated.len() + self.failed.len()
	}
}
