//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::TriggerActivation: Trigger activation for certain events
//!
//! ## Contract
//!
//! - Trigger activation for certain events.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {
	/// Trigger activation for certain events
	///
	/// Returns one result per extension the event reached, including the ones
	/// that failed to activate: a failure is carried in the entry's `error`
	/// instead of being logged and dropped.
	pub async fn TriggerActivation(
		&self,

		event: &str,

		_context: &ActivationContext::EngineActivationContext,
	) -> Result<Vec<ActivationResult>> {
		dev_log!("extensions", "Triggering activation for event: {}", event);

		let activation_event =
			ActivationEvent::EventActivationEvent::FromStr(event)?;

		let mut Matches: Vec<String> = Vec::new();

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
						contributes: Vec::new(),
						error: Some(format!("{:#}", error)),
						extension_id: extension_id.clone(),
						success: false,
						time_ms: 0,
					});
				},
			}
		}

		Ok(results)
	}
}

use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::sync::{RwLock, Semaphore};

use crate::{
	Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::ExtensionManager::{
			Contract::{
				ExtensionState::ContractExtensionState as ExtensionState,
				ExtensionType::ContractExtensionType as ExtensionType,
			},
			ExtensionExtensionManager as ExtensionManagerImpl,
		},
		Runtime::Activation::{
			Contract::{
				ActivationError::ContractActivationError as ActivationError,
				Result::ActivationResult,
			},
			Engine::{
				ActivationContext,
				ActivationEngine::EngineActivationEngine,
				ActivationHandler,
				WildMatch,
			},
			Event::{ActivationEvent, ActivationRecord},
		},
	},
	WASM::{
		Bridge::EventDispatcher::{
			BridgeEventDispatcher as GuestEventDispatcher,
			EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		},
		Engine::ModuleLoader::EngineModuleLoader as ModuleLoaderImpl,
	},
	dev_log,
};
