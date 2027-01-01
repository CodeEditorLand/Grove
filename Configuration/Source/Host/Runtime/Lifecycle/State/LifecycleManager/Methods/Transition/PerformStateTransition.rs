//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Transition::PerformStateTransition: Perform actual state transition
//!
//! ## Contract
//!
//! - Perform actual state transition.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {

	/// Perform actual state transition
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) async fn PerformStateTransition(
		&self,

		extension_id:&str,

		event:LifecycleEvent,

		new_state:LifecycleState,
	) -> Result<()> {
		// Only the manager's handler and state map are updated; callbacks and
		// failure handling live in `transition`.

		dev_log!(
			"lifecycle",

			"Performing state transition for extension {}: {:?} -> {:?}",

			extension_id,

			event,

			new_state
		);

		// Update state
		self.handlers.update(extension_id, |_, handler| {
			handler.state = new_state;

			handler.last_state_change = Some(Hosted::Time::Now_Seconds::Fn());
		});

		let _ = self.states.insert(extension_id.to_string(), new_state);

		Ok(())
	}
}

use std::sync::Arc;

use anyhow::Result;

use tokio::sync::RwLock;

use crate::{
	Host::Runtime::Lifecycle::{
		Event::{
			LifecycleEvent::EventLifecycleEvent as LifecycleEvent,
			LifecycleEventRecord::EventLifecycleEventRecord as LifecycleEventRecord,
		},
		State::{
			LifecycleManager::StateLifecycleManager,
			LifecycleState::StateLifecycleState as LifecycleState,
		},
	},
	dev_log,
};
