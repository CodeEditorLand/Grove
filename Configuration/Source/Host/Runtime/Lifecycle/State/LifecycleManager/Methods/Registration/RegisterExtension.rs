//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Registration::RegisterExtension: Register an extension for lifecycle management
//!
//! ## Contract
//!
//! - Register an extension for lifecycle management.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register an extension for lifecycle management
	pub async fn RegisterExtension(
		&self,

		extension_id:&str,

		initial_state:LifecycleState,
	) -> Result<()> {
		dev_log!(
			"extensions",
			"Registering extension for lifecycle management: {}",
			extension_id
		);

		let _ = self.handlers.insert(
			extension_id.to_string(),
			LifecycleHandlerInfo {
				extension_id:extension_id.to_string(),
				last_state_change:Some(
					std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						.map(|d| d.as_secs())
						.unwrap_or(0),
				),
				state:initial_state,
				supported_events:vec![
					LifecycleEvent::Initialize,
					LifecycleEvent::Start,
					LifecycleEvent::Stop,
					LifecycleEvent::Dispose,
					LifecycleEvent::Reload,
					LifecycleEvent::Suspend,
					LifecycleEvent::Resume,
				],
			},
		);

		let _ = self.states.insert(extension_id.to_string(), initial_state);

		dev_log!("extensions", "Extension registered: {}", extension_id);

		Ok(())
	}
}

use crate::Host::Runtime::Lifecycle::State::LifecycleManager::Struct;

use crate::Host::Runtime::Lifecycle::State::LifecycleManager::Contract::LifecycleHandlerInfo::Struct as LifecycleHandlerInfo;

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
