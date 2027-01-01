//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Dispatch::DispatchEventToActive: Deliver one event to every active extension's guest
//!
//! ## Contract
//!
//! - Deliver one event to every active extension's guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {
	/// Deliver one event to every active extension's guest.
	pub async fn DispatchEventToActive(
		&self,

		event: &str,

		payload: &serde_json::Value,
	) -> Vec<EventDispatchResult> {
		let mut Active: Vec<String> = Vec::new();

		let _ = self.event_handlers.scan::<String, ()>(.., |ID, Handler| {
			if Handler.is_active {
				Active.push(ID.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let mut Results = Vec::new();

		for extension_id in Active {
			match self.events.DispatchEvent(&extension_id, event, payload).await
			{
				Ok(result) => Results.push(result),

				Err(error) => {
					Results.push(EventDispatchResult {
						delivered: false,
						duration_ms: 0,
						error: Some(error.to_string()),
						event: event.to_string(),
						extension_id,
						handler: None,
						status: None,
					});
				},
			}
		}

		Results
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
