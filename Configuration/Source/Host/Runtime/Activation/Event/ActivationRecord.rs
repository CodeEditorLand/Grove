//! # Host::Runtime::Activation::Event::ActivationRecord: one activation result
//!
//! ## Contract
//!
//! - Serializable record of one activation: extension id, event strings, Unix
//!   timestamp, duration in milliseconds, success flag and optional error.
//! - `MUST` serialize `Events` under the external key `"events"`.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; `ActivationEngine` owns
//!   recording outcomes.

/// Activation record for tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventActivationRecord {
	/// Extension ID
	pub extension_id: String,

	/// Activation events
	#[serde(rename = "events")]
	pub Events: Vec<String>,

	/// Activation time (Unix timestamp)
	pub timestamp: u64,

	/// Duration in milliseconds
	pub duration_ms: u64,

	/// Success flag
	pub success: bool,

	/// Error message (if failed)
	pub error: Option<String>,
}

// Kind subject for one activation history record row.
Common::Define_Notice_Kind!(
	ActivationRecordKind,
	"GroveActivationRecord",
	EventActivationRecord,
	Columns = [
		"extension_id",
		"Events",
		"timestamp",
		"duration_ms",
		"success",
		"error"
	]
);

/// Canonical Container row for one activation history record.
pub type ActivationRecordRow = Common::Notice::Container<ActivationRecordKind>;

use serde::{Deserialize, Serialize};
