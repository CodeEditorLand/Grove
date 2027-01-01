//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Transition::DetermineNextState: Determine the next state based on current state and event
//!
//! ## Contract
//!
//! - Determine the next state based on current state and event.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {

	/// Determine the next state based on current state and event
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) fn DetermineNextState(
		&self,

		current_state:LifecycleState,

		event:LifecycleEvent,
	) -> Result<LifecycleState> {
		match (current_state, event.clone()) {
			(LifecycleState::Created, LifecycleEvent::Initialize) => {
				Ok(LifecycleState::Initializing)
			},

			(LifecycleState::Initializing, LifecycleEvent::Start) => {
				Ok(LifecycleState::Running)
			},

			(LifecycleState::Running, LifecycleEvent::Suspend) => {
				Ok(LifecycleState::Suspending)
			},

			(LifecycleState::Suspending, _) => Ok(LifecycleState::Suspended),

			(LifecycleState::Suspended, LifecycleEvent::Resume) => {
				Ok(LifecycleState::Running)
			},

			(LifecycleState::Suspended, LifecycleEvent::Reload) => {
				Ok(LifecycleState::Running)
			},

			(LifecycleState::Suspended, LifecycleEvent::Stop) => {
				Ok(LifecycleState::Stopping)
			},

			(LifecycleState::Running, LifecycleEvent::Stop) => {
				Ok(LifecycleState::Stopping)
			},

			(LifecycleState::Stopping, _) => Ok(LifecycleState::Stopped),

			(
				LifecycleState::Stopped
				| LifecycleState::Suspended
				| LifecycleState::Error,

				LifecycleEvent::Dispose,
			) => Ok(LifecycleState::Disposing),

			(LifecycleState::Disposing, _) => Ok(LifecycleState::Disposed),

			(LifecycleState::Running, LifecycleEvent::Reload) => {
				Ok(LifecycleState::Running)
			},

			_ => {
				Err(anyhow::anyhow!(
					"Invalid transition from {:?} with event {:?}",

					current_state,

					event
				))
			},
		}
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
