//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetRegisteredExtensions: Get all registered extensions
//!
//! ## Contract
//!
//! - Get all registered extensions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {

	/// Get all registered extensions
	pub async fn GetRegisteredExtensions(&self) -> Vec<String> {
		self.handlers.range_cloned::<String, _>(..).map(|(ID, _)| ID).collect()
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
