//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::Activate: Activate an extension
//!
//! ## Contract
//!
//! - Activate an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {
	/// Activate an extension
	pub async fn activate(
		&self,

		extension_id: &str,
	) -> Result<ActivationResult> {
		dev_log!("extensions", "Activating extension: {}", extension_id);

		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		// Get extension info
		let extension_info = self
			.extension_manager
			.GetExtension(extension_id)
			.await
			.ok_or_else(|| {
				anyhow::anyhow!("Extension not found: {}", extension_id)
			})?;

		// Check if already active
		let AlreadyActive = self
			.event_handlers
			.read(extension_id, |_, handler| handler.is_active)
			.unwrap_or(false);

		if AlreadyActive {
			dev_log!(
				"extensions",
				"warn: extension already active: {}",
				extension_id
			);

			return Ok(ActivationResult {
				contributes: Vec::new(),
				error: None,
				extension_id: extension_id.to_string(),
				success: true,
				time_ms: 0,
			});
		}

		// Parse activation events
		let activation_events: Result<
			Vec<ActivationEvent::EventActivationEvent>,
		> = extension_info
			.Body
			.activation_events
			.iter()
			.map(|e| ActivationEvent::EventActivationEvent::FromStr(e))
			.collect();

		let activation_events = activation_events
			.with_context(|| "Failed to parse activation events")?;

		// Create activation context
		let context = ActivationContext::EngineActivationContext::default();

		// Run the activation through the extension-type dispatcher.
		let activation_result = G!(Take_Ok(
			self.PerformActivation(extension_id, &context).await,
			result,
			error,
			{
				// A failed activation is still an activation: it is
				// recorded before the error is returned, so the history is
				// not a list of successes only.
				self.RecordActivation(
					extension_id,
					&extension_info.Body.activation_events,
					Clock.Uptime().as_millis() as u64,
					false,
					Some(format!("{:#}", error)),
				)
				.await;

				// Mark the extension as errored so a retry or a status
				// read sees the failed activation.
				let _ = self
					.extension_manager
					.UpdateState(extension_id, ExtensionState::Error)
					.await;

				return Err(error.context("Activation failed"));
			}
		));

		let elapsed_ms = Clock.Uptime().as_millis() as u64;

		// Record activation, keeping the timestamp for the event handler
		let activation_timestamp = self
			.RecordActivation(
				extension_id,
				&extension_info.Body.activation_events,
				elapsed_ms,
				activation_result.success,
				activation_result.error.clone(),
			)
			.await;

		// Update extension state
		self.extension_manager
			.UpdateState(extension_id, ExtensionState::Activated)
			.await?;

		self.extension_manager.RecordActivationTime(elapsed_ms).await;

		// Register handler
		let _ = self.event_handlers.insert(
			extension_id.to_string(),
			ActivationHandler::ActivationHandler {
				activation_function: "activate".to_string(),
				Events: activation_events,
				extension_id: extension_id.to_string(),
				is_active: true,
				last_activation: Some(activation_timestamp),
			},
		);

		dev_log!(
			"extensions",
			"Extension activated in {}ms: {}",
			elapsed_ms,
			extension_id
		);

		Ok(ActivationResult {
			contributes: extension_info.Body.capabilities.clone(),
			error: activation_result.error,
			extension_id: extension_id.to_string(),
			success: activation_result.success,
			time_ms: elapsed_ms,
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
			BridgeEventDispatcher as GuestEventDispatcher,
			EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		},
		Engine::ModuleLoader::EngineModuleLoader as ModuleLoaderImpl,
	},
	dev_log,
};
