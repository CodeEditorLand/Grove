//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Registration::UnregisterExtension: Unregister an extension from lifecycle management
//!
//! ## Contract
//!
//! - Unregister an extension from lifecycle management.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
