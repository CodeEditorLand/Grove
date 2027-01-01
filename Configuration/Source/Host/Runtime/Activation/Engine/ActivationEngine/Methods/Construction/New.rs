//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Construction::New: Create a new activation engine
//!
//! ## Contract
//!
//! - Create a new activation engine.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {
	/// Create a new activation engine
	pub fn new(
		extension_manager: Arc<ExtensionManagerImpl>,

		config: HostConfig,
	) -> Self {
		let runtime = extension_manager.WASMRuntime();

		let module_loader = Arc::new(ModuleLoaderImpl::new(
			Arc::clone(runtime),
			runtime.config().clone(),
		));

		let activation_bound = config.ActivationConcurrency();

		use crate::WASM::Engine::ModuleLoader::EngineModuleLoader as ModuleLoaderImpl;

		Self {
			activation_bound,

			activation_history: Arc::new(RwLock::new(Vec::new())),

			activation_slots: Arc::new(Semaphore::new(activation_bound)),

			config,

			event_handlers: Arc::new(BBTreeMap::new()),

			events: Arc::new(GuestEventDispatcher::new()),

			extension_manager,

			module_loader,
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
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
