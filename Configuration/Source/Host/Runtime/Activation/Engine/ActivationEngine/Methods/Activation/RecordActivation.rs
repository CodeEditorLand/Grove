//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::RecordActivation: Append one entry to the activation history
//!
//! ## Contract
//!
//! - Append one entry to the activation history.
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
	/// Append one entry to the activation history
	///
	/// Returns the timestamp the record was stamped with, which the event
	/// handler keeps as its `last_activation`.
	pub(in crate::Host::Runtime::Activation::Engine::ActivationEngine) async fn RecordActivation(
		&self,

		extension_id:&str,

		Events:&[String],

		duration_ms:u64,

		success:bool,

		error:Option<String>,
	) -> u64 {
		let record = ActivationRecord::Struct {
			duration_ms,

			error,

			Events:Events.to_vec(),

			extension_id:extension_id.to_string(),

			success,

			timestamp:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),
		};

		let timestamp = record.timestamp;

		self.activation_history.write().await.push(record);

		timestamp
	}
}
