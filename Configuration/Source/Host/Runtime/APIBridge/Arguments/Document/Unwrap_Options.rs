//! # Host::Runtime::APIBridge::Arguments::Document::Unwrap_Options: Unwrap a dialog options argument: either the options object itself or a
//!
//! ## Contract
//!
//! - Unwrap a dialog options argument: either the options object itself or a.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Unwrap a dialog options argument: either the options object itself or a
/// `{ options: ... }` wrapper.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],
) -> serde_json::Value {

	match Args.first() {
		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("options")
				.cloned()
				.unwrap_or_else(|| serde_json::Value::Object(Object.clone()))
		},

		Some(Value) => Value.clone(),

		None => serde_json::Value::Null,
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
