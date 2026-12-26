//! # Host::Runtime::APIBridge::Arguments::Document::Arg_Handles: Extract one or many handle ids from a dispose argument
//!
//! ## Contract
//!
//! - Extract one or many handle ids from a dispose argument.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract one or many handle ids from a dispose argument.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],
) -> Vec<String> {

	match Args.first() {
		Some(serde_json::Value::String(Handle)) => vec![Handle.clone()],

		Some(serde_json::Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Item| {
					match Item {
						serde_json::Value::String(Handle) => {
							Some(Handle.clone())
						},

						serde_json::Value::Object(Object) => {
							Object
								.get("handle")
								.or_else(|| Object.get("id"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				})
				.collect()
		},

		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("handle")
				.or_else(|| Object.get("id"))
				.and_then(serde_json::Value::as_str)
				.map(|Handle| vec![Handle.to_string()])
				.unwrap_or_default()
		},

		_ => Vec::new(),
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
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
