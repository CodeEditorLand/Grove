//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Registration::UnregisterExtension: Unregister an extension from lifecycle management
//!
//! ## Contract
//!
//! - Unregister an extension from lifecycle management.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {

	/// Unregister an extension from lifecycle management
	pub async fn UnregisterExtension(&self, extension_id:&str) -> Result<()> {
		dev_log!(
			"extensions",

			"Unregistering extension from lifecycle management: {}",

			extension_id
		);

		self.handlers.remove(extension_id);

		self.states.remove(extension_id);

		dev_log!("extensions", "Extension unregistered: {}", extension_id);

		Ok(())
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
