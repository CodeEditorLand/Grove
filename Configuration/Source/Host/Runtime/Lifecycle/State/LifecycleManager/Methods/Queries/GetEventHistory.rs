//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetEventHistory: Get event history
//!
//! ## Contract
//!
//! - Get event history.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {

	/// Get event history
	pub async fn GetEventHistory(&self) -> Vec<LifecycleEventRecord> {
		self.event_history.read().await.clone()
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
