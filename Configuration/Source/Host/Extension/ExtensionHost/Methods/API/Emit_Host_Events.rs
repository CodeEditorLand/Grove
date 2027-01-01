//! # Host::Extension::ExtensionHost::Methods::API::Emit_Host_Events: Emit the workbench events that follow a successful file-system call
//!
//! ## Contract
//!
//! - Emit the workbench events that follow a successful file-system call.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {

	/// Emit the workbench events that follow a successful file-system call.
	pub(in crate::Host::Extension::ExtensionHost) async fn Emit_Host_Events(
		&self,

		method:&str,

		arguments:&[serde_json::Value],
	) {
		let mut Events:Vec<(&str, serde_json::Value)> = Vec::new();

		match method {
			"workspace.fs.createDirectory" | "workspace.fs.writeFile" => {
				if let Some(URI) = arguments.first() {
					Events.push((
						"workspace.onDidCreateFiles",

						json!({ "files": [URI] }),
					));
				}
			},

			"workspace.fs.delete" => {
				if let Some(URI) = arguments.first() {
					Events.push((
						"workspace.onDidDeleteFiles",

						json!({ "files": [URI] }),
					));
				}
			},

			"workspace.fs.rename" => {
				if let (Some(Old), Some(New)) =
					(arguments.first(), arguments.get(1))

				{
					Events.push((
						"workspace.onDidRenameFiles",

						json!({ "files": [{ "newUri": New, "oldUri": Old }] }),
					));
				}
			},

			"workspace.fs.copy" => {
				if let Some(Target) = arguments.get(1) {
					Events.push((
						"workspace.onDidCreateFiles",

						json!({ "files": [Target] }),
					));
				}
			},

			_ => {},
		}

		for (Event, Payload) in Events {
			let _ = self.api_bridge.EmitEvent(Event, &Payload).await;
		}
	}
}

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use serde_json::json;

use tokio::sync::RwLock;

use crate::{
	Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::{
			ExtensionHost::ExtensionExtensionHost,
			ExtensionManager::ExtensionExtensionManager as ExtensionManagerImpl,
		},
		Runtime::{
			APIBridge::{
				APIBridgeImpl::APIBridgeAPIBridgeImpl as APIBridgeImpl,
				Contract::{
					APICallRequest::ContractAPICallRequest as APICallRequest,
					APICallResponse::ContractAPICallResponse as APICallResponse,
				},
			},
			Activation,
			Activation::{
				Contract::Result::ActivationResult,
				Event::ActivationReport::{self, Failure},
			},
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::{
		Bridge::EventDispatcher::EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		Engine::Runtime::{
			Contract::WASMConfig::WASMConfiguration as WASMConfig,
			EngineRuntime as WASMRuntime,
		},
	},
	dev_log,
};
