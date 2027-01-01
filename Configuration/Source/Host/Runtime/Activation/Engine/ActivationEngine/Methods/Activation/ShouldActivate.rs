//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::ShouldActivate: Check if extension should activate for given event
//!
//! ## Contract
//!
//! - Check if extension should activate for given event.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {

	/// Check if extension should activate for given event
	pub(in crate::Host::Runtime::Activation::Engine::ActivationEngine) fn ShouldActivate(
		&self,

		activation_event:&ActivationEvent::EventActivationEvent,

		Events:&[ActivationEvent::EventActivationEvent],
	) -> bool {
		Events.iter().any(|e| {
			match (e, activation_event) {
				(ActivationEvent::EventActivationEvent::Star, _) => true,
				(ActivationEvent::EventActivationEvent::Custom(pattern), _) => {
					WildMatch::EngineWildMatch::new(pattern)
						.matches(activation_event.ToString().as_str())
				},
				_ => e == activation_event,
			}
		})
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
