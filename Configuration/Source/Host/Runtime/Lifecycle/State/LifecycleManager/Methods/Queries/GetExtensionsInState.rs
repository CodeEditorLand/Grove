//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetExtensionsInState: Get extensions in a specific state
//!
//! ## Contract
//!
//! - Get extensions in a specific state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {

	/// Get extensions in a specific state
	pub async fn GetExtensionsInState(
		&self,

		state:LifecycleState,
	) -> Vec<String> {
		self.states
			.range_cloned::<String, _>(..)
			.filter(|(_, s)| *s == state)
			.map(|(ID, _)| ID)
			.collect()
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
