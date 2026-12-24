//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetState: Get the current state of an extension
//!
//! ## Contract
//!
//! - Get the current state of an extension.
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
	/// Get the current state of an extension
	pub async fn GetState(&self, extension_id:&str) -> Option<LifecycleState> {
		self.states.read(extension_id, |_, state| *state)
	}
}
