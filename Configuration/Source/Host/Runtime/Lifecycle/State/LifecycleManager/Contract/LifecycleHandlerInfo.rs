//! # Host::Runtime::Lifecycle::State::LifecycleManager::Contract::LifecycleHandlerInfo: handler record
//!
//! ## Contract
//!
//! - `ContractLifecycleHandlerInfo`: extension id, current state, supported events and last state
//!   change timestamp.
//!
//! ## Limits
//!
//! - Private to the manager module; read only by the manager.

/// Information about a lifecycle handler
#[derive(Debug, Clone)]
pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) struct ContractLifecycleHandlerInfo {

	/// Extension ID
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) extension_id:
		String,

	/// Current state
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) state:
		LifecycleState,

	/// Supported events
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) supported_events:
		Vec<LifecycleEvent>,

	/// Last state change timestamp
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) last_state_change:
		Option<u64>,
}

use crate::Host::Runtime::Lifecycle::{
	Event::LifecycleEvent::EventLifecycleEvent as LifecycleEvent,
	State::LifecycleState::StateLifecycleState as LifecycleState,
};
