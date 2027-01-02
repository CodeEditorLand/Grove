//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::Call: Handle an API call from an extension
//!
//! ## Contract
//!
//! - Handle an API call from an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Handle an API call from an extension
	pub async fn Call(
		&self,

		request: APICallRequest,
	) -> Result<APICallResponse> {
		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		dev_log!(
			"extensions",
			"Handling API call: {} from extension {}",
			request.api_method,
			request.extension_id
		);

		// One tree lookup decides existence and captures the dispatch entry;
		// `ExecuteMethod` would otherwise repeat the same read.
		let Entry =
			self.api_methods.read(&request.api_method, |_, method_info| {
				(method_info.builtin.clone(), method_info.handler.clone())
			});

		let Some(Entry) = Entry else {
			return Ok(APICallResponse {
				correlation_id: request.correlation_id,
				data: None,
				error: Some(format!(
					"API method not found: {}",
					request.api_method
				)),
				success: false,
			});
		};

		// Execute the registered handler for the method.
		let result = match Entry.0 {
			Some(Builtin) => {
				self.DispatchBuiltin(
					&request.extension_id,
					Builtin.as_ref(),
					&request.arguments,
				)
				.await
			},

			None => {
				match Entry.1 {
					Some(handler) => {
						handler(&request.extension_id, &request.arguments)
					},

					None => {
						Err(anyhow::anyhow!(
							"Method '{}' has no handler",
							request.api_method
						))
					},
				}
			},
		};

		let elapsed_us = Clock.Uptime().as_micros() as u64;

		// Update statistics
		let mut stats = self.stats.write().await;

		stats.total_calls += 1;

		if result.is_ok() {
			stats.successful_calls += 1;
		} else {
			stats.failed_calls += 1;
		}

		// Update average latency across every dispatched call
		stats.avg_latency_us = (stats.avg_latency_us * (stats.total_calls - 1)
			+ elapsed_us)
			/ stats.total_calls;

		// Update method statistics
		{
			self.api_methods.update(&request.api_method, |_, method| {
				method.call_count += 1;

				method.total_time_us += elapsed_us;
			});
		}

		dev_log!(
			"extensions",
			"API call {} completed in {}µs",
			request.api_method,
			elapsed_us
		);

		match result {
			Ok(data) => {
				Ok(APICallResponse {
					correlation_id: request.correlation_id,
					data: Some(data),
					error: None,
					success: true,
				})
			},

			Err(e) => {
				Ok(APICallResponse {
					correlation_id: request.correlation_id,
					data: None,
					error: Some(e.to_string()),
					success: false,
				})
			},
		}
	}
}

use std::sync::Arc;

use anyhow::Result;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::CompletionCompletionItem as CompletionItem,
			Document::TextDocumentIdentifier::DocumentTextDocumentIdentifier as TextDocumentIdentifier,
			Geometry::Position::GeometryPosition as Position,
		},
		VSCode::{
			Contract::{
				Disposable::ContractDisposable as Disposable,
				DocumentSelector::ContractDocumentSelector as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::ExtensionSurfaceVSCodeAPI as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::CompletionItemProviderCompletionContext as CompletionContext,
				CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
		},
	},
	Host::Runtime::APIBridge::{
		APIBridgeImpl::APIBridgeAPIBridgeImpl,
		Contract::{
			APICallRequest::ContractAPICallRequest as APICallRequest,
			APICallResponse::ContractAPICallResponse as APICallResponse,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
