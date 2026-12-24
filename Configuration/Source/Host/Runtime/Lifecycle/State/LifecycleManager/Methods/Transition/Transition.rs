//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Transition::Transition: Transition an extension to a new state
//!
//! ## Contract
//!
//! - Transition an extension to a new state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Transition an extension to a new state
	pub async fn transition(
		&self,

		extension_id:&str,

		event:LifecycleEvent,
	) -> Result<LifecycleState> {
		dev_log!(
			"lifecycle",
			"Transitioning extension {} with event: {:?}",
			extension_id,
			event
		);

		let start = std::time::Instant::now();

		// Get current state
		let current_state =
			self.GetState(extension_id).await.ok_or_else(|| {
				anyhow::anyhow!("Extension not found: {}", extension_id)
			})?;

		// Refuse an event the extension did not declare as supported.
		let Supported = self
			.handlers
			.read(extension_id, |_, handler| {
				handler.supported_events.contains(&event)
			})
			.unwrap_or(false);

		if !Supported {
			return Err(anyhow::anyhow!(
				"Event {:?} is not supported by extension {}",
				event,
				extension_id
			));
		}

		// Clone event for later use before moving it
		let event_clone = event.clone();

		// Determine new state based on event
		let new_state = self.DetermineNextState(current_state, event)?;

		// Update the manager's recorded state, then invoke callbacks; a failing
		// callback rolls the state back to `current_state`.
		self.PerformStateTransition(
			extension_id,
			event_clone.clone(),
			new_state,
		)
		.await?;

		let Callbacks = self
			.callbacks
			.read()
			.ok()
			.and_then(|Map| Map.read(extension_id, |_, List| List.clone()))
			.unwrap_or_default();

		for Callback in Callbacks {
			if let Err(e) = Callback(&event_clone, current_state, new_state) {
				self.PerformStateTransition(
					extension_id,
					event_clone.clone(),
					LifecycleState::Error,
				)
				.await?;

				let record = LifecycleEventRecord {
					duration_ms:start.elapsed().as_millis() as u64,

					error:Some(e.to_string()),

					event:event_clone,

					extension_id:extension_id.to_string(),

					new_state:LifecycleState::Error,

					previous_state:current_state,

					success:false,

					timestamp:std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						.map(|d| d.as_secs())
						.unwrap_or(0),
				};

				self.event_history.write().await.push(record);

				return Err(e);
			}
		}

		let elapsed_ms = start.elapsed().as_millis() as u64;

		// Record event
		let record = LifecycleEventRecord {
			duration_ms:elapsed_ms,

			error:None,

			event:event_clone,

			extension_id:extension_id.to_string(),

			new_state,

			previous_state:current_state,

			success:true,

			timestamp:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),
		};

		self.event_history.write().await.push(record);

		dev_log!(
			"lifecycle",
			"Extension {} transitioned from {:?} to {:?} in {}ms",
			extension_id,
			current_state,
			new_state,
			elapsed_ms
		);

		Ok(new_state)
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
