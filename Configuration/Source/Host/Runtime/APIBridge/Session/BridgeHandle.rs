//! # Host::Runtime::APIBridge::Session::BridgeHandle: One live handle returned to an extension by a create/register built-in
//!
//! ## Contract
//!
//! - One live handle returned to an extension by a create/register built-in.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// One live handle returned to an extension by a create/register built-in.
pub(in crate::Host::Runtime::APIBridge) struct Struct {

	/// Built-in method that created the handle.
	pub(in crate::Host::Runtime::APIBridge) method:String,

	/// Extension that owns the handle.
	pub(in crate::Host::Runtime::APIBridge) extension_id:String,

	/// The view/provider/command id the handle was created for.
	pub(in crate::Host::Runtime::APIBridge) id:String,

	/// Namespace registration to dispose when the handle is disposed.
	pub(in crate::Host::Runtime::APIBridge) disposable:Disposable,

	/// Creation data exposed to per-object built-ins (name, view id, options).
	pub(in crate::Host::Runtime::APIBridge) data:serde_json::Value,

	/// Mutable local state for per-object built-ins (items, visibility,
	/// value).
	pub(in crate::Host::Runtime::APIBridge) state:
		Arc<std::sync::Mutex<serde_json::Value>>,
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
