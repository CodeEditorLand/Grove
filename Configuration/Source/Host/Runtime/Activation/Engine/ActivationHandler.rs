//! # Host::Runtime::Activation::Engine::ActivationHandler: one extension's activation state
//!
//! ## Contract
//!
//! - Holds the extension id, parsed activation events, activation function
//!   name, active flag and last activation timestamp.
//! - `MUST NOT` perform transitions: the record is plain data with no methods.
//!
//! ## Limits
//!
//! - Nothing at this level: plain data struct; `ActivationEngine` owns
//!   transitions.

/// Activation handler for an extension
#[derive(Debug, Clone)]
pub(crate) struct ActivationHandler {
	/// Extension ID
	pub extension_id: String,

	/// Activation events
	pub Events: Vec<ActivationEvent::EventActivationEvent>,

	/// Activation function path
	pub activation_function: String,

	/// Whether extension is currently active
	pub is_active: bool,

	/// Last activation time
	pub last_activation: Option<u64>,
}

use crate::Host::Runtime::Activation::Event::ActivationEvent;
