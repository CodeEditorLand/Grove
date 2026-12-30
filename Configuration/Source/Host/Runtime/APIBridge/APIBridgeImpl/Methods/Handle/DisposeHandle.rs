//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::DisposeHandle: Dispose one live handle and undo the state it created
//!
//! ## Contract
//!
//! - Dispose one live handle and undo the state it created.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
	Host::Runtime::APIBridge::APIBridgeImpl::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
