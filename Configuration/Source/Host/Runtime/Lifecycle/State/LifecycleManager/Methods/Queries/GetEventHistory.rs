//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetEventHistory: Get event history
//!
//! ## Contract
//!
//! - Get event history.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Get event history
	pub async fn GetEventHistory(&self) -> Vec<LifecycleEventRecord> {
		self.event_history.read().await.clone()
	}
}
