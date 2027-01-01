//! # Host::Runtime::Activation::Contract::Result: the outcome of activating one extension
//!
//! ## Contract
//!
//! - Holds extension id, success flag, duration in milliseconds, optional error
//!   string and contributed item names.
//! - `MUST` carry `time_ms` and `error` on the same value, so a success states
//!   its duration and a failure states its reason.
//!
//! ## Limits
//!
//! - `time_ms` may be `0` for an already-active extension, a non-WASM extension
//!   or a failed `TriggerActivation` entry.
//! - `error` is a formatted string, not a typed `ActivationError`.

/// Extension activation result
#[derive(Debug, Clone)]
pub struct ActivationResult {
	/// Extension ID
	pub extension_id: String,

	/// Activation success
	pub success: bool,

	/// Activation time in milliseconds
	pub time_ms: u64,

	/// Error message if failed
	pub error: Option<String>,

	/// Contributed items
	pub contributes: Vec<String>,
}
