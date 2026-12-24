//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::TriggerActivation: Trigger activation for certain events
//!
//! ## Contract
//!
//! - Trigger activation for certain events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Runtime::Activation::Engine::ActivationEngine::Struct;

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::{Context, Result};
use tokio::sync::{RwLock, Semaphore};

use crate::{
	Host::{
		Configuration::Config::Struct as HostConfig,
		Extension::ExtensionManager::{
			Contract::{
				ExtensionState::Enum as ExtensionState,
				ExtensionType::Enum as ExtensionType,
			},
			Struct as ExtensionManagerImpl,
		},
		Runtime::Activation::{
			Contract::{ActivationError::Enum as ActivationError, Result::ActivationResult},
			Engine::{ActivationContext, ActivationHandler, WildMatch},
			Event::{ActivationEvent, ActivationRecord},
		},
	},
	WASM::{
		Bridge::EventDispatcher::{
			EventDispatchResult::Struct as EventDispatchResult,
			Struct as GuestEventDispatcher,
		},
		Engine::ModuleLoader::Struct as ModuleLoaderImpl,
	},
	dev_log,
};

impl Struct {
	/// Trigger activation for certain events
	///
	/// Returns one result per extension the event reached, including the ones
	/// that failed to activate: a failure is carried in the entry's `error`
	/// instead of being logged and dropped.
	pub async fn TriggerActivation(
		&self,

		event:&str,

		_context:&ActivationContext::Struct,
	) -> Result<Vec<ActivationResult>> {
		dev_log!("extensions", "Triggering activation for event: {}", event);

		let activation_event =
			ActivationEvent::Enum::FromStr(event)?;

		let mut Matches:Vec<String> = Vec::new();

		let _ = self.event_handlers.scan::<String, ()>(
			..,
			|ExtensionID, handler| {
				// Check if extension should activate on this event
				if !handler.is_active
					&& self.ShouldActivate(&activation_event, &handler.Events)
				{
					Matches.push(ExtensionID.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		let mut results = Vec::new();

		for extension_id in Matches {
			dev_log!(
				"extensions",
				"Activating extension {} for event: {}",
				extension_id,
				event
			);

			match self.activate(&extension_id).await {
				Ok(result) => results.push(result),

				Err(error) => {
					dev_log!(
						"extensions",
						"warn: failed to activate extension {} for event {}: \
						 {:#}",
						extension_id,
						event,
						error
					);

					// The result list is the caller's only view of this
					// event, so a failure is an entry, not a log line.
					results.push(ActivationResult {
						contributes:Vec::new(),
						error:Some(format!("{:#}", error)),
						extension_id:extension_id.clone(),
						success:false,
						time_ms:0,
					});
				},
			}
		}

		Ok(results)
	}
}
