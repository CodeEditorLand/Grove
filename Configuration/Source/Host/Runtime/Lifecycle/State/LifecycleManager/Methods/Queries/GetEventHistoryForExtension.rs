//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetEventHistoryForExtension: Get event history for a specific extension
//!
//! ## Contract
//!
//! - Get event history for a specific extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {

	/// Get event history for a specific extension
	pub async fn GetEventHistoryForExtension(
		&self,

		extension_id:&str,
	) -> Vec<LifecycleEventRecord> {
		self.event_history
			.read()
			.await
			.iter()
			.filter(|r| r.extension_id == extension_id)
			.cloned()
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
