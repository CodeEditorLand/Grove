//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Construction::New: Create a new lifecycle manager
//!
//! ## Contract
//!
//! - Create a new lifecycle manager.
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
	/// Create a new lifecycle manager
	pub fn new() -> Self {
		Self {
			callbacks:Arc::new(std::sync::RwLock::new(BBTreeMap::new())),

			event_history:Arc::new(RwLock::new(Vec::new())),

			handlers:Arc::new(BBTreeMap::new()),

			states:Arc::new(BBTreeMap::new()),
		}
	}
}
