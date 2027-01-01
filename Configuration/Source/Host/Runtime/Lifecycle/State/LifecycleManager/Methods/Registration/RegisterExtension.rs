//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Registration::RegisterExtension: Register an extension for lifecycle management
//!
//! ## Contract
//!
//! - Register an extension for lifecycle management.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {
	/// Register an extension for lifecycle management
	pub async fn RegisterExtension(
		&self,

		extension_id: &str,

		initial_state: LifecycleState,
	) -> Result<()> {
		dev_log!(
			"extensions",
			"Registering extension for lifecycle management: {}",
			extension_id
		);

		let _ = self.handlers.insert(
			extension_id.to_string(),
			LifecycleHandlerInfo {
				extension_id: extension_id.to_string(),
				last_state_change: Some(Hosted::Time::Now_Seconds::Fn()),
				state: initial_state,
				supported_events: vec![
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
			LifecycleManager::{
				Contract::LifecycleHandlerInfo::ContractLifecycleHandlerInfo as LifecycleHandlerInfo,
				StateLifecycleManager,
			},
			LifecycleState::StateLifecycleState as LifecycleState,
		},
	},
	dev_log,
};
