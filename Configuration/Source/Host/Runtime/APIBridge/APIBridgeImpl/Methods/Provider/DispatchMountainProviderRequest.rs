//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Provider::DispatchMountainProviderRequest: Dispatch one Mountain `$provide*`/`$prepare*`/`$resolve*`/`$release*`
//!
//! ## Contract
//!
//! - Dispatch one Mountain `$provide*`/`$prepare*`/`$resolve*`/`$release*`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Runtime::APIBridge::APIBridgeImpl::Struct;

use crate::Host::Runtime::APIBridge::Arguments::Provider::Provider_Registration_Of::Fn as Provider_Registration_Of;
use crate::Host::Runtime::APIBridge::Arguments::Provider::Provider_Request_Handle::Fn as Provider_Request_Handle;
use crate::Host::Runtime::APIBridge::Arguments::Provider::Provider_Request_Arguments::Fn as Provider_Request_Arguments;

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::Struct as CompletionItem,
			Document::TextDocumentIdentifier::Struct as TextDocumentIdentifier,
			Geometry::Position::Struct as Position,
		},
		VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				DocumentSelector::Type as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::Struct as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::Struct as CompletionContext,
				CompletionItemProvider::Trait as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{EventDispatchResult::Struct as EventDispatchResult, Struct as GuestEventDispatcher},
	dev_log,
};

impl Struct {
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

		method:&str,

		args:&serde_json::Value,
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
