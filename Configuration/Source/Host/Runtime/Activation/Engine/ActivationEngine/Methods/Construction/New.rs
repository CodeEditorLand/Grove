//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Construction::New: Create a new activation engine
//!
//! ## Contract
//!
//! - Create a new activation engine.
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
	/// Create a new activation engine
	pub fn new(
		extension_manager:Arc<ExtensionManagerImpl>,

		config:HostConfig,
	) -> Self {
		use crate::WASM::Engine::ModuleLoader::Struct as ModuleLoaderImpl;

		let runtime = extension_manager.WASMRuntime();

		let module_loader = Arc::new(ModuleLoaderImpl::new(
			Arc::clone(runtime),
			runtime.config().clone(),
		));

		let activation_bound = config.ActivationConcurrency();

		Self {
			activation_bound,

			activation_history:Arc::new(RwLock::new(Vec::new())),

			activation_slots:Arc::new(Semaphore::new(activation_bound)),

			config,

			event_handlers:Arc::new(BBTreeMap::new()),

			events:Arc::new(GuestEventDispatcher::new()),

			extension_manager,

			module_loader,
		}
	}
}
