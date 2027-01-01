//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::DisposeHandle: Dispose one live handle and undo the state it created
//!
//! ## Contract
//!
//! - Dispose one live handle and undo the state it created.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Dispose one live handle and undo the state it created.
	///
	/// Returns `false` for an unknown or already-disposed handle.
	pub fn DisposeHandle(&self, handle:&str) -> bool {
		let Some(Record) = self.handles.remove(handle) else {
			return false;
		};

		match Record.method.as_str() {
			"commands.registerCommand" => {
				let Owners = self
					.command_registrations
					.get_cloned(&Record.id)
					.unwrap_or_default();

				let Remaining:Vec<String> = Owners
					.into_iter()
					.filter(|Owner| Owner.as_str() != Record.extension_id)
					.collect();

				if Remaining.is_empty() {
					let _ = self.command_registrations.remove(&Record.id);

					// No extension owns the id any more: drop the local
					// host-routed command marker too.
					let _ = self.api.commands.UnregisterCommand(&Record.id);
				} else {
					let _ = self
						.command_registrations
						.insert(Record.id.clone(), Remaining);
				}
			},

			"commands.registerTextEditorCommand" => {
				let Owners = self
					.text_editor_command_registrations
					.get_cloned(&Record.id)
					.unwrap_or_default();

				let Remaining:Vec<String> = Owners
					.into_iter()
					.filter(|Owner| Owner.as_str() != Record.extension_id)
					.collect();

				if Remaining.is_empty() {
					let _ = self
						.text_editor_command_registrations
						.remove(&Record.id);

					let _ = self.api.commands.UnregisterCommand(&Record.id);
				} else {
					let _ = self
						.text_editor_command_registrations
						.insert(Record.id.clone(), Remaining);
				}
			},

			_ => {},
		}

		if Self::IsEventMethod(&Record.method) {
			self.RemoveSubscription(&Record.extension_id, &Record.method);
		}

		self.RemoveProviderRegistration(
			&Record.method,

			&Record.id,

			&Record.extension_id,
		);

		self.RemoveProviderRegistration(
			&Record.method,

			handle,

			&Record.extension_id,
		);

		Record.disposable.dispose();

		true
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
	Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
