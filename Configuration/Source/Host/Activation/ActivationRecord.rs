//! # Host::Activation::ActivationRecord: one activation result
//!
//! ## What this is
//!
//! The serializable record of one extension activation: extension id, events,
//! Unix timestamp, duration in milliseconds, success flag and optional error
//! message.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the activation
//!   engine owns recording outcomes.

use serde::{Deserialize, Serialize};

/// Activation record for tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Extension ID
	pub extension_id:String,

	/// Activation events
	#[serde(rename = "events")]
	pub Events:Vec<String>,

	/// Activation time (Unix timestamp)
	pub timestamp:u64,

	/// Duration in milliseconds
	pub duration_ms:u64,

	/// Success flag
	pub success:bool,

	/// Error message (if failed)
	pub error:Option<String>,
}
