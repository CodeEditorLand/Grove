//! # Host::Runtime::APIBridge::Arguments::Provider::Arg_Provider_ID: Derive the id a provider registration is keyed by
//!
//! ## Contract
//!
//! - Derive the id a provider registration is keyed by.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Derive the id a provider registration is keyed by.
///
/// VS Code provider registrations are not uniform: `window.createTreeView`
/// and the namespace `register*` methods take a string id first, while
/// `languages.register*Provider` takes a selector object or array first. The
/// selector's first `language` is used as the key when present; otherwise a
/// fresh handle is minted so the registration still has a unique key and the
/// returned handle can route callbacks back to the guest.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Method:&str,
) -> String {

	if let Ok(ID) = Arg_Str(Args, 0, Method) {
		return ID;
	}

	match Args.first() {
		Some(serde_json::Value::Object(Object)) => {
			if let Some(ID) = Object
				.get("id")
				.or_else(|| Object.get("viewId"))
				.or_else(|| Object.get("viewType"))
				.and_then(serde_json::Value::as_str)

			{
				return ID.to_string();
			}

			if let Some(Language) = Object
				.get("language")
				.or_else(|| Object.get("languageId"))
				.and_then(serde_json::Value::as_str)

			{
				return Language.to_string();
			}

			return format!(
				"{}-{}",

				Method,

				serde_json::to_string(&serde_json::Value::Object(
					Object.clone()
				))
				.unwrap_or_default()
			);
		},

		Some(serde_json::Value::Array(Items)) => {
			for Item in Items {
				if let Some(Object) = Item.as_object() {
					if let Some(Language) = Object
						.get("language")
						.or_else(|| Object.get("languageId"))
						.and_then(serde_json::Value::as_str)

					{
						return Language.to_string();
					}
				}
			}

			return format!(
				"{}-{}",

				Method,

				serde_json::to_string(&serde_json::Value::Array(Items.clone()))
					.unwrap_or_default()
			);
		},

		_ => {},
	}

	format!("{}-default", Method)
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
	Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str::Fn as Arg_Str,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
