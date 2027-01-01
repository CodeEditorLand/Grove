//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::RegisterBuiltinMethods: Register every built-in method row with the shared dispatcher
//!
//! ## Contract
//!
//! - Register every built-in method row from the typed `BuiltinMethods` row
//!   owner with the shared dispatcher: each row installs one `APIMethodInfo`
//!   with the row's name, description and built-in dispatch name.
//! - `MUST` keep the typed `BuiltinMethods::Rows` the only built-in method
//!   list: no tuple table and no per-method literal lives here, and every row
//!   names one `DispatchBuiltin` arm (mechanism: `BuiltinMethods::Rows`).
//!
//! ## Limits
//!
//! - Registration only; dispatch stays in `DispatchBuiltin`.

impl APIBridgeAPIBridgeImpl {
	/// Register every built-in method row with the shared dispatcher.
	pub(in crate::Host::Runtime::APIBridge) fn RegisterBuiltinMethods(&self) {
		for Row in BuiltinMethods::Rows() {
			let _ = self.api_methods.insert(
				Row.Name.to_string(),
				APIMethodInfo {
					builtin: Some(Cow::Borrowed(Row.Name)),

					call_count: 0,

					description: Cow::Borrowed(Row.Description),

					handler: None,

					is_async: true,

					name: Cow::Borrowed(Row.Name),

					parameters: None,

					returns: None,

					total_time_us: 0,
				},
			);
		}

		dev_log!("extensions", "Registered built-in VS Code API methods");
	}
}

use std::{borrow::Cow, sync::Arc};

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
		APIBridgeImpl::{
			APIBridgeAPIBridgeImpl,
			Methods::Registration::BuiltinMethods,
		},
		Contract::APIMethodInfo::ContractAPIMethodInfo as APIMethodInfo,
		Session::Selection::SessionSelection as Selection,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
