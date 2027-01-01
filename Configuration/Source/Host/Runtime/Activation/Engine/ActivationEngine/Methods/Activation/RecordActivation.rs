//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::RecordActivation: Append one entry to the activation history
//!
//! ## Contract
//!
//! - Append one entry to the activation history.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {
	/// Append one entry to the activation history
	///
	/// Returns the timestamp the record was stamped with, which the event
	/// handler keeps as its `last_activation`.
	pub(in crate::Host::Runtime::Activation::Engine::ActivationEngine) async fn RecordActivation(
		&self,

		extension_id: &str,

		Events: &[String],

		duration_ms: u64,

		success: bool,

		error: Option<String>,
	) -> u64 {
		let timestamp = Hosted::Time::Now_Seconds::Fn();

		let record = ActivationRecord::ActivationRecordRow::From_Body(
			format!("Grove.ActivationRecord/{extension_id}/{timestamp}"),
			ActivationRecord::EventActivationRecord {
				duration_ms,

				error,

				Events: Events.to_vec(),

				extension_id: extension_id.to_string(),

				success,

				timestamp,
			},
		);

		self.activation_history.write().await.push(record);

		timestamp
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
			BridgeEventDispatcher as GuestEventDispatcher,
			EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		},
		Engine::ModuleLoader::EngineModuleLoader as ModuleLoaderImpl,
	},
	dev_log,
};
