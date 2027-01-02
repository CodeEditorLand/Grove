//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Registration::RegisterCallback: register a transition callback for `extension_id`, invoked after each successful transition
//!
//! ## Contract
//!
//! - register a transition callback for `extension_id`, invoked after each
//!   successful transition.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl StateLifecycleManager {
	/// Register a transition callback for `extension_id`, invoked after each
	/// successful transition with `(event, previous, next)`; a failing
	/// callback rolls the transition back and its error is returned.
	pub fn RegisterCallback(
		&self,

		extension_id: &str,

		callback: LifecycleCallback,
	) {
		if let Ok(mut Callbacks) = self.callbacks.write() {
			let Updated = Callbacks.update(extension_id, |_, List| {
				List.push(callback.clone());
			});

			if Updated.is_none() {
				let _ =
					Callbacks.insert(extension_id.to_string(), vec![callback]);
			}
		}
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
				Contract::LifecycleCallback::ContractLifecycleCallback as LifecycleCallback,
				StateLifecycleManager,
			},
			LifecycleState::StateLifecycleState as LifecycleState,
		},
	},
	dev_log,
};
