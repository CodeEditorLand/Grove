//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetState: Get the current state of an extension
//!
//! ## Contract
//!
//! - Get the current state of an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {

	/// Get the current state of an extension
	pub async fn GetState(&self, extension_id:&str) -> Option<LifecycleState> {
		self.states.read(extension_id, |_, state| *state)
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
