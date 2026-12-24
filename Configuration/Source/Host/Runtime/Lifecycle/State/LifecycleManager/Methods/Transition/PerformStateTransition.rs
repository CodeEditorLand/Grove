//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Transition::PerformStateTransition: Perform actual state transition
//!
//! ## Contract
//!
//! - Perform actual state transition.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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

			handler.last_state_change = Some(
				std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|d| d.as_secs())
					.unwrap_or(0),
			);
		});

		let _ = self.states.insert(extension_id.to_string(), new_state);

		Ok(())
	}
}

use crate::Host::Runtime::Lifecycle::State::LifecycleManager::Struct;

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use tokio::sync::RwLock;

use crate::{
	Host::Runtime::Lifecycle::{
		Event::{
			LifecycleEvent::Enum as LifecycleEvent,
			LifecycleEventRecord::Struct as LifecycleEventRecord,
		},
		State::LifecycleState::Enum as LifecycleState,
	},
	dev_log,
};
