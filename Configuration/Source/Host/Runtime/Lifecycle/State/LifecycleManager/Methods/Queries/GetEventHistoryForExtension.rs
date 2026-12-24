//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetEventHistoryForExtension: Get event history for a specific extension
//!
//! ## Contract
//!
//! - Get event history for a specific extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
