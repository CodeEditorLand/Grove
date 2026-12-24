//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Dispatch::DispatchEvent: Deliver one event notification to one activated extension's guest
//!
//! ## Contract
//!
//! - Deliver one event notification to one activated extension's guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Deliver one event notification to one activated extension's guest.
	pub async fn DispatchEvent(
		&self,

		extension_id:&str,

		event:&str,

		payload:&serde_json::Value,
	) -> Result<EventDispatchResult> {
		self.events.DispatchEvent(extension_id, event, payload).await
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
