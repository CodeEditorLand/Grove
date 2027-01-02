//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::HandleState::Provider_Handle: retain a provider registration under its derived provider id and return the JSON handle object
//!
//! ## Contract
//!
//! - retain a provider registration under its derived provider id and return
//!   the JSON handle object.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Retain a provider registration under its derived provider id and return
	/// the JSON handle object.
	pub(in crate::Host::Runtime::APIBridge) fn Provider_Handle(
		&self,

		extension_id: &str,

		method: &str,

		args: &[serde_json::Value],

		disposable: Disposable,
	) -> serde_json::Value {
		let ID = Arg_Provider_ID(args, method);

		self.Handle_Result(
			extension_id,
			method,
			&ID,
			disposable,
			serde_json::json!({}),
		)
	}
}

use std::sync::Arc;

use anyhow::Result;
use base64::Engine;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::CompletionCompletionItem as CompletionItem,
			Document::TextDocumentIdentifier::DocumentTextDocumentIdentifier as TextDocumentIdentifier,
			Geometry::Position::GeometryPosition as Position,
		},
		VSCode::{
			Contract::{
				Disposable::ContractDisposable as Disposable,
				DocumentSelector::ContractDocumentSelector as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::ExtensionSurfaceVSCodeAPI as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::CompletionItemProviderCompletionContext as CompletionContext,
				CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
		},
	},
	Host::Runtime::APIBridge::{
		APIBridgeImpl::APIBridgeAPIBridgeImpl,
		Arguments::Provider::Arg_Provider_ID::Fn as Arg_Provider_ID,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
