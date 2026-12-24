//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::ShouldActivate: Check if extension should activate for given event
//!
//! ## Contract
//!
//! - Check if extension should activate for given event.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Check if extension should activate for given event
	pub(in crate::Host::Runtime::Activation::Engine::ActivationEngine) fn ShouldActivate(
		&self,

		activation_event:&ActivationEvent::Enum,

		Events:&[ActivationEvent::Enum],
	) -> bool {
		Events.iter().any(|e| {
			match (e, activation_event) {
				(ActivationEvent::Enum::Star, _) => true,
				(ActivationEvent::Enum::Custom(pattern), _) => {
					WildMatch::Struct::new(pattern)
						.matches(activation_event.ToString().as_str())
				},
				_ => e == activation_event,
			}
		})
	}
}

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
