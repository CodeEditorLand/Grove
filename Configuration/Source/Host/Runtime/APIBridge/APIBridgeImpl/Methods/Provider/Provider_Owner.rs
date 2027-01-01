//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Provider::Provider_Owner: Resolve the extension that owns a provider callback route
//!
//! ## Contract
//!
//! - `Provider_Owner(<Provider>, <ID>) -> Option<String>`: returns the most
//!   recent extension registered under `provider:id`.
//! - `$provideTreeChildren` is routed through
//!   `window.registerTreeDataProvider`, while an extension may register the
//!   same tree provider through `window.createTreeView`'s `treeDataProvider`
//!   option instead; when the primary key has no owner, the tree-view
//!   registration under the same id is used.
//!
//! ## Limits
//!
//! - The alias fallback applies only between the two tree-provider registration
//!   built-ins; other provider kinds resolve by exact key.

impl APIBridgeAPIBridgeImpl {

	/// Resolve the extension whose provider registration should receive a
	/// callback for `provider` and `id`.
	pub(in crate::Host::Runtime::APIBridge) fn Provider_Owner(
		&self,

		provider:&str,

		id:&str,
	) -> Option<String> {
		let Lookup = |Method:&str| -> Option<String> {
			self.provider_registrations
				.get_cloned(&format!("{}:{}", Method, id))
				.and_then(|Owners| Owners.into_iter().last())
		};

		if let Some(Owner) = Lookup(provider) {
			return Some(Owner);
		}

		(match provider {
			"window.registerTreeDataProvider" => Some("window.createTreeView"),

			"window.createTreeView" => Some("window.registerTreeDataProvider"),

			_ => None,
		})
		.and_then(Lookup)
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
	Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
