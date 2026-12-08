//! # Host::Activation::Result: the outcome of activating one extension
//!
//! ## What this is
//!
//! What happened when one extension was activated: which extension, whether it
//! succeeded, how long it took, the error when it failed, and what it
//! contributed.
//!
//! ## What it refuses
//!
//! - A success without a time: `time_ms` is part of the record, so an
//!   activation cannot be reported without saying how long it took.
//! - A failure without a reason: `error` is carried on the same value, so a
//!   failed activation is not reduced to `success: false`.

/// Extension activation result
#[derive(Debug, Clone)]
pub struct ActivationResult {
	/// Extension ID
	pub extension_id:String,

	/// Activation success
	pub success:bool,

	/// Activation time in milliseconds
	pub time_ms:u64,

	/// Error message if failed
	pub error:Option<String>,

	/// Contributed items
	pub contributes:Vec<String>,
}
