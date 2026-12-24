//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Dispatch::CallProvider: Call a provider callback on one activated extension's guest
//!
//! ## Contract
//!
//! - Call a provider callback on one activated extension's guest.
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
	/// Call a provider callback on one activated extension's guest.
	pub async fn CallProvider(
		&self,

		extension_id:&str,

		provider:&str,

		id:&str,

		callback:&str,

		args:serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		self.events
			.CallProvider(extension_id, provider, id, callback, args)
			.await
	}
}
