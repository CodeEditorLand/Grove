//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Provider::DispatchMountainProviderRequest: dispatch one Mountain `$provide*`/`$prepare*`/`$resolve*`/`$release*` reverse request to the guest that registered the matching provider
//!
//! ## Contract
//!
//! - dispatch one Mountain `$provide*`/`$prepare*`/`$resolve*`/`$release*`
//!   reverse request to the guest that registered the matching provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Dispatch one Mountain `$provide*`/`$prepare*`/`$resolve*`/`$release*`
	/// reverse request to the guest that registered the matching provider.
	///
	/// `method` is the ext-host protocol method name and `args` its positional
	/// argument array (or an object carrying `args` and/or `handle`). The
	/// provider registration built-in is resolved through
	/// `Provider_Registration_Of`, the provider handle is read from the first
	/// argument, and the request is forwarded through `InvokeProviderCallback`
	/// with the original method as the guest callback name.
	///
	/// Returns `Ok(None)` when the method is not a mapped provider request, the
	/// handle is missing, no registration is known for the handle, or no guest
	/// dispatcher is wired.
	pub async fn DispatchMountainProviderRequest(
		&self,

		method: &str,

		args: &serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let Some(provider) = Provider_Registration_Of(method) else {
			return Ok(None);
		};

		let Some(handle) = Provider_Request_Handle(args) else {
			return Ok(None);
		};

		self.InvokeProviderCallback(
			provider,
			&handle,
			method,
			Provider_Request_Arguments(args),
		)
		.await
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
		Arguments::Provider::{
			Provider_Registration_Of::Fn as Provider_Registration_Of,
			Provider_Request_Arguments::Fn as Provider_Request_Arguments,
			Provider_Request_Handle::Fn as Provider_Request_Handle,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
