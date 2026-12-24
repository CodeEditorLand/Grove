//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetRegisteredExtensions: Get all registered extensions
//!
//! ## Contract
//!
//! - Get all registered extensions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get all registered extensions
	pub async fn GetRegisteredExtensions(&self) -> Vec<String> {
		self.handlers.range_cloned::<String, _>(..).map(|(ID, _)| ID).collect()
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
