//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::Deactivate: Deactivate an extension
//!
//! ## Contract
//!
//! - Deactivate an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Deactivate an extension
	pub async fn deactivate(&self, extension_id:&str) -> Result<()> {
		dev_log!("extensions", "Deactivating extension: {}", extension_id);

		// Remove handler
		self.event_handlers.remove(extension_id);

		// Drop the live guest so its store and memory are released.
		self.events.UnregisterGuest(extension_id);

		// Update extension state
		self.extension_manager
			.UpdateState(extension_id, ExtensionState::Deactivated)
			.await?;

		dev_log!("extensions", "Extension deactivated: {}", extension_id);

		Ok(())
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
