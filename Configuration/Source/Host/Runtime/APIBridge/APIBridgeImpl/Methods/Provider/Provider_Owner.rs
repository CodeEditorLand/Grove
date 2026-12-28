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

impl Struct {

	/// Resolve the extension whose provider registration should receive a
	/// callback for `provider` and `id`.
	pub(in crate::Host::Runtime::APIBridge) fn Provider_Owner(
		&self,

		provider:&str,

		id:&str,
	) -> Option<String> {
		let Lookup = |Method:&str| -> Option<String> {
			let Key = format!("{}:{}", Method, id);

			self.provider_registrations
				.get_cloned(&Key)
				.and_then(|Owners| Owners.into_iter().last())
		};

		if let Some(Owner) = Lookup(provider) {
			return Some(Owner);
		}

		let Alias = match provider {
			"window.registerTreeDataProvider" => Some("window.createTreeView"),

			"window.createTreeView" => Some("window.registerTreeDataProvider"),

			_ => None,
		};

		Alias.and_then(Lookup)
	}
}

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
	Host::Runtime::APIBridge::APIBridgeImpl::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
