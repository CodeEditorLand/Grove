//! # Host::Runtime::APIBridge::Arguments::Scalar::Arg_URI: Extract a URI argument: a string or an object with `uri`/`fsPath`/`path`
//!
//! ## Contract
//!
//! - Extract a URI argument: a string or an object with `uri`/`fsPath`/`path`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract a URI argument: a string or an object with `uri`/`fsPath`/`path`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,

	Method:&str,
) -> Result<String> {

	match Args.get(Index) {
		Some(serde_json::Value::String(URI)) => Ok(URI.clone()),

		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("uri")
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("path"))
				.and_then(serde_json::Value::as_str)
				.map(String::from)
				.ok_or_else(|| {
					anyhow::anyhow!("{} needs a uri argument {}", Method, Index)
				})
		},

		_ => {
			Err(anyhow::anyhow!(
				"{} needs a string or object argument {}",

				Method,

				Index
			))
		},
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
