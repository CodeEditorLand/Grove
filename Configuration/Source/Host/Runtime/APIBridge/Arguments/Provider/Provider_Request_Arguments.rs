//! # Host::Runtime::APIBridge::Arguments::Provider::Provider_Request_Arguments: Normalize a Mountain provider request's arguments into the positional
//!
//! ## Contract
//!
//! - Normalize a Mountain provider request's arguments into the positional.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Normalize a Mountain provider request's arguments into the positional
/// array passed to the guest: an array is kept, an object with an `args`
/// array uses it, and any other value is wrapped in a one-element array.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&serde_json::Value,
) -> serde_json::Value {

	match Args {
		serde_json::Value::Array(Items) => {
			serde_json::Value::Array(Items.clone())
		},

		serde_json::Value::Object(Object) => {
			match Object.get("args") {
				Some(serde_json::Value::Array(Items)) => {
					serde_json::Value::Array(Items.clone())
				},

				_ => serde_json::Value::Array(vec![Args.clone()]),
			}
		},

		Other => serde_json::Value::Array(vec![Other.clone()]),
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
