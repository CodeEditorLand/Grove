//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Dispatch::CallProvider: Call a provider callback on one activated extension's guest
//!
//! ## Contract
//!
//! - Call a provider callback on one activated extension's guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {
	/// Call a provider callback on one activated extension's guest.
	pub async fn CallProvider(
		&self,

		extension_id: &str,

		provider: &str,

		id: &str,

		callback: &str,

		args: serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		self.events
			.CallProvider(extension_id, provider, id, callback, args)
			.await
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
