//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries::GetExtensionsInState: Get extensions in a specific state
//!
//! ## Contract
//!
//! - Get extensions in a specific state.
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
