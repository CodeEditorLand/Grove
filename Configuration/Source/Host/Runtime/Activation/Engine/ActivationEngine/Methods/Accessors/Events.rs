//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Accessors::Events: The dispatcher that owns live WASM guests for event delivery
//!
//! ## Contract
//!
//! - The dispatcher that owns live WASM guests for event delivery.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {

	/// The dispatcher that owns live WASM guests for event delivery.
	pub fn Events(&self) -> &Arc<GuestEventDispatcher> { &self.events }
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
