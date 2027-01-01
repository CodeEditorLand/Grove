//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Dispatch::DispatchEvent: Deliver one event notification to one activated extension's guest
//!
//! ## Contract
//!
//! - Deliver one event notification to one activated extension's guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {
	/// Deliver one event notification to one activated extension's guest.
	pub async fn DispatchEvent(
		&self,

		extension_id: &str,

		event: &str,

		payload: &serde_json::Value,
	) -> Result<EventDispatchResult> {
		self.events.DispatchEvent(extension_id, event, payload).await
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
