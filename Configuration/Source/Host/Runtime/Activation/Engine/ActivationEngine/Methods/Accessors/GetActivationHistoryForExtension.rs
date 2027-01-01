//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Accessors::GetActivationHistoryForExtension: Get activation history for a specific extension
//!
//! ## Contract
//!
//! - Get activation history for a specific extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {

	/// Get activation history for a specific extension
	pub async fn GetActivationHistoryForExtension(
		&self,

		extension_id:&str,
	) -> Vec<ActivationRecord::ActivationRecordRow> {
		self.activation_history
			.read()
			.await
			.iter()
			.filter(|r| r.Body.extension_id == extension_id)
			.cloned()
			.collect()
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
			EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
			BridgeEventDispatcher as GuestEventDispatcher,
		},
		Engine::ModuleLoader::EngineModuleLoader as ModuleLoaderImpl,
	},
	dev_log,
};
