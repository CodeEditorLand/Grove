//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Construction::New: Create a new lifecycle manager
//!
//! ## Contract
//!
//! - Create a new lifecycle manager.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {
	/// Create a new lifecycle manager
	pub fn new() -> Self {
		Self {
			callbacks: Arc::new(std::sync::RwLock::new(BBTreeMap::new())),

			event_history: Arc::new(RwLock::new(Vec::new())),

			handlers: Arc::new(BBTreeMap::new()),

			states: Arc::new(BBTreeMap::new()),
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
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
