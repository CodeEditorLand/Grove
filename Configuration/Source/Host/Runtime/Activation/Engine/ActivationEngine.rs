//! # Host::Runtime::Activation::Engine::ActivationEngine: extension activation engine
//!
//! ## Contract
//!
//! - `EngineActivationEngine`: owns the extension manager, module loader, host
//!   config, activation bound, permit pool, event handlers, activation history
//!   and live-guest dispatcher.
//! - `Methods::Construction::New::new(<ExtensionManager>, <Config>) -> Self`:
//!   builds the engine with the configured activation bound.
//! - `Methods::Accessors::{MaxConcurrentActivations, Events,
//!   GetActivationHistory, GetActivationHistoryForExtension}` expose the bound,
//!   dispatcher and history.
//! - `Methods::Dispatch::{DispatchEvent, DispatchEventToActive, CallProvider}`
//!   deliver events and provider callbacks to live guests.
//! - `Methods::Activation::{activate, deactivate, TriggerActivation,
//!   ShouldActivate, PerformActivation, RecordActivation}` run the activation
//!   lifecycle.
//! - `MUST` run guest calls on a blocking thread and release the permit after
//!   the activation attempt.
//!
//! ## Limits
//!
//! - `TriggerActivation` converts a failure into `ActivationResult::error`
//!   formatted with `{:#}`, losing the typed `ActivationError`.
//! - A failed activation in `activate` is recorded, the extension state is set
//!   to `Error` and the handler is not marked active.
//! - The engine does not build an `ActivationReport`; `ExtensionHost` does.
//! - A live guest keeps its store and memory after activation; `deactivate`
//!   unregisters and drops it. Event dispatch is fire-and-forget.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Methods`: `Accessors`, `Activation`, `Construction`, `Dispatch`.

pub mod Methods;

/// Activation engine for managing extension activation
pub struct EngineActivationEngine {
	/// Extension manager
	extension_manager: Arc<ExtensionManagerImpl>,

	/// Module loader - used for the WASM activation path
	module_loader: Arc<ModuleLoaderImpl>,

	/// Host configuration
	config: HostConfig,

	/// How many guest activations may run at once
	activation_bound: usize,

	/// Blocking-thread permits for guest activation
	///
	/// Each running guest holds one permit for the whole `activate` call, so
	/// the number of guests occupying blocking threads cannot exceed
	/// `activation_bound`.
	activation_slots: Arc<Semaphore>,

	/// Event handlers mapping
	event_handlers:
		Arc<BBTreeMap<String, ActivationHandler::ActivationHandler>>,

	/// Activation history
	activation_history: Arc<RwLock<Vec<ActivationRecord::ActivationRecordRow>>>,

	/// Live WASM guests and host-to-guest event/callback delivery.
	events: Arc<GuestEventDispatcher>,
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
			Engine::{ActivationContext, ActivationHandler, WildMatch},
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
