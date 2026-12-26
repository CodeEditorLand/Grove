//! # Host::Runtime::APIBridge::Arguments::Scalar::Arg_Strings: Extract an argument as `Vec<String>`, accepting a string or an array of
//!
//! ## Contract
//!
//! - Extract an argument as `Vec<String>`, accepting a string or an array of.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract an argument as `Vec<String>`, accepting a string or an array of
/// strings/objects with a `label` field.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,
) -> Vec<String> {

	match Args.get(Index) {
		Some(serde_json::Value::String(Text)) => vec![Text.clone()],

		Some(serde_json::Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Item| {
					match Item {
						serde_json::Value::String(Text) => Some(Text.clone()),

						serde_json::Value::Object(Object) => {
							Object
								.get("label")
								.or_else(|| Object.get("value"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				})
				.collect()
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
