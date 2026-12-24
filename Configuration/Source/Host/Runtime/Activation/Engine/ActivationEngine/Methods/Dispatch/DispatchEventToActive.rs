//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Dispatch::DispatchEventToActive: Deliver one event to every active extension's guest
//!
//! ## Contract
//!
//! - Deliver one event to every active extension's guest.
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
	/// Deliver one event to every active extension's guest.
	pub async fn DispatchEventToActive(
		&self,

		event:&str,

		payload:&serde_json::Value,
	) -> Vec<EventDispatchResult> {
		let mut Active:Vec<String> = Vec::new();

		let _ = self.event_handlers.scan::<String, ()>(.., |Id, Handler| {
			if Handler.is_active {
				Active.push(Id.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let mut Results = Vec::new();

		for extension_id in Active {
			match self.events.DispatchEvent(&extension_id, event, payload).await
			{
				Ok(result) => Results.push(result),

				Err(error) => {
					Results.push(EventDispatchResult {
						delivered:false,
						duration_ms:0,
						error:Some(error.to_string()),
						event:event.to_string(),
						extension_id,
						handler:None,
						status:None,
					});
				},
			}
		}

		Results
	}
}
