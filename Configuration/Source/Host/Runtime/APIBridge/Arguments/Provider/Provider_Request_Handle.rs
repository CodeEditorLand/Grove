//! # Host::Runtime::APIBridge::Arguments::Provider::Provider_Request_Handle: Read the provider handle from the first argument of a Mountain provider
//!
//! ## Contract
//!
//! - Read the provider handle from the first argument of a Mountain provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

/// Read the provider handle from the first argument of a Mountain provider
/// request: a non-empty string, or an object carrying `handle`,
/// `providerHandle`, `viewId` or `id`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(Args:&serde_json::Value) -> Option<String> {
	let First = match Args {
		serde_json::Value::Array(Items) => Items.first()?,

		serde_json::Value::Object(Object) => {
			Object
				.get("args")
				.and_then(serde_json::Value::as_array)
				.and_then(|Items| Items.first())
				.unwrap_or(Args)
		},

		_ => Args,
	};

	match First {
		serde_json::Value::String(Handle) if !Handle.is_empty() => {
			Some(Handle.clone())
		},

		serde_json::Value::Object(Object) => {
			Object
				.get("handle")
				.or_else(|| Object.get("providerHandle"))
				.or_else(|| Object.get("viewId"))
				.or_else(|| Object.get("id"))
				.and_then(serde_json::Value::as_str)
				.filter(|Handle| !Handle.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}
