//! # Host::Runtime::APIBridge::Arguments::Document::Arg_Items: Extract an item argument as JSON values: a single string/object or an
//!
//! ## Contract
//!
//! - Extract an item argument as JSON values: a single string/object or an.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract an item argument as JSON values: a single string/object or an
/// array of items. Keeps object fields (description, detail, picked) intact
/// for `quickInput:showQuickPick`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,
) -> Vec<serde_json::Value> {

	match Args.get(Index) {
		Some(serde_json::Value::Array(Items)) => Items.clone(),

		Some(serde_json::Value::String(_))

		| Some(serde_json::Value::Object(_)) => vec![Args[Index].clone()],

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
