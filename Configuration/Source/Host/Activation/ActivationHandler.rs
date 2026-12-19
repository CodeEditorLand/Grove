//! # Host::Activation::ActivationHandler: one extension's activation state
//!
//! ## What this is
//!
//! The activation handler record for an extension: extension id, activation
//! events, activation function path, active flag and last activation time.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; the activation engine
//!   owns transitions.

use crate::Host::Activation::ActivationEvent;

/// Activation handler for an extension
#[derive(Debug, Clone)]
pub(crate) struct ActivationHandler {
	/// Extension ID
	pub extension_id:String,

	/// Activation events
	pub Events:Vec<ActivationEvent::ActivationEvent>,

	/// Activation function path
	pub activation_function:String,

	/// Whether extension is currently active
	pub is_active:bool,

	/// Last activation time
	pub last_activation:Option<u64>,
}
