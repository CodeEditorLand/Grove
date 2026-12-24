//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Transition::TriggerEvent: Trigger a lifecycle event for an extension
//!
//! ## Contract
//!
//! - Trigger a lifecycle event for an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Trigger a lifecycle event for an extension
	pub async fn TriggerEvent(
		&self,

		extension_id:&str,

		event:LifecycleEvent,
	) -> Result<()> {
		dev_log!(
			"lifecycle",
			"Triggering lifecycle event for {}: {:?}",
			extension_id,
			event
		);

		self.transition(extension_id, event).await?;

		Ok(())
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
