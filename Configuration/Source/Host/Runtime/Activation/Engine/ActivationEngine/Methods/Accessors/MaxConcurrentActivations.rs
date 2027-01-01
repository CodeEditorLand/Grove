//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Accessors::MaxConcurrentActivations: Number of guest activations this engine will run at once
//!
//! ## Contract
//!
//! - Number of guest activations this engine will run at once.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {

	/// Number of guest activations this engine will run at once
	///
	/// The same value sizes the permit pool, so this is the bound the
	/// `activate` call actually runs under, not a declaration beside it.
	pub fn MaxConcurrentActivations(&self) -> usize { self.activation_bound }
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
