//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Registration::RegisterCallback: Register a transition callback for `extension_id`, invoked after each
//!
//! ## Contract
//!
//! - Register a transition callback for `extension_id`, invoked after each.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Runtime::Lifecycle::State::LifecycleManager::Struct;

use crate::Host::Runtime::Lifecycle::State::LifecycleManager::Contract::LifecycleCallback::Type as LifecycleCallback;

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
	/// Register a transition callback for `extension_id`, invoked after each
	/// successful transition with `(event, previous, next)`; a failing
	/// callback rolls the transition back and its error is returned.
	pub fn RegisterCallback(
		&self,

		extension_id:&str,

		callback:LifecycleCallback,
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
