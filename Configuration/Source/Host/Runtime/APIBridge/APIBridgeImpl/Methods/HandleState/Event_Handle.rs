//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::HandleState::Event_Handle: Retain an event subscription's namespace `Disposable` under its derived
//!
//! ## Contract
//!
//! - Retain an event subscription's namespace `Disposable` under its derived.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Runtime::APIBridge::APIBridgeImpl::Struct;

use crate::Host::Runtime::APIBridge::Arguments::Provider::Arg_Provider_Id::Fn as Arg_Provider_Id;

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

impl Struct {
	/// Retain an event subscription's namespace `Disposable` under its derived
	/// event id and return the JSON handle object.
	pub(in crate::Host::Runtime::APIBridge) fn Event_Handle(
		&self,

		extension_id:&str,

		method:&str,

		args:&[serde_json::Value],

		disposable:Disposable,
	) -> serde_json::Value {
		let ID = Arg_Provider_Id(args, method);

		self.Handle_Result(
			extension_id,
			method,
			&ID,
			disposable,
			serde_json::json!({}),
		)
	}
}
