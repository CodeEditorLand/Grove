//! # Host::Runtime::APIBridge::Arguments::Scalar::Arg_Stringish: Extract a string or array-of-strings argument as `Option<String>`
//!
//! ## Contract
//!
//! - Extract a string or array-of-strings argument as `Option<String>`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract a string or array-of-strings argument as `Option<String>`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,
) -> Option<String> {

	match Args.get(Index) {
		Some(serde_json::Value::String(Text)) => Some(Text.clone()),

		Some(serde_json::Value::Array(Items)) => {
			let Parts:Vec<String> = Items
				.iter()
				.filter_map(|Item| Item.as_str().map(String::from))
				.collect();

			if Parts.is_empty() { None } else { Some(Parts.join(",")) }
		},

		_ => None,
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
