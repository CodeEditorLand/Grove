//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session::RemoveExtension: purge every subscription, provider registration, command and retained handle owned by `extension_id`, disposing the handles
//!
//! ## Contract
//!
//! - purge every subscription, provider registration, command and retained
//!   handle owned by `extension_id`, disposing the handles.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Purge every subscription, provider registration, command and retained
	/// handle owned by `extension_id`, disposing the handles.
	///
	/// Called by `ExtensionHost::deactivate` so a deactivated extension no
	/// longer receives events and its provider callbacks are no longer routed.
	/// Returns the number of records removed.
	pub fn RemoveExtension(&self, extension_id: &str) -> usize {
		let mut Removed = 0usize;

		let mut EventKeys: Vec<String> = Vec::new();

		let _ = self.event_subscriptions.scan::<String, ()>(.., |Event, _| {
			EventKeys.push(Event.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Event in EventKeys {
			let Subscribers =
				self.event_subscriptions.get_cloned(&Event).unwrap_or_default();

			if Subscribers.iter().any(|ID| ID == extension_id) {
				let Remaining: Vec<String> = Subscribers
					.into_iter()
					.filter(|ID| ID != extension_id)
					.collect();

				if Remaining.is_empty() {
					let _ = self.event_subscriptions.remove(&Event);
				} else {
					let _ = self.event_subscriptions.insert(Event, Remaining);
				}

				Removed += 1;
			}
		}

		let mut ProviderKeys: Vec<String> = Vec::new();

		let _ = self.provider_registrations.scan::<String, ()>(
			..,
			|Key, Owners| {
				if Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
					ProviderKeys.push(Key.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		for Key in ProviderKeys {
			// Prune only this extension from the key's owner list; providers
			// other extensions registered under the same key stay routable.
			let Remaining: Vec<String> = self
				.provider_registrations
				.get_cloned(&Key)
				.unwrap_or_default()
				.into_iter()
				.filter(|Owner| Owner.as_str() != extension_id)
				.collect();

			if Remaining.is_empty() {
				let _ = self.provider_registrations.remove(&Key);
			} else {
				let _ = self.provider_registrations.insert(Key, Remaining);
			}

			Removed += 1;
		}

		let mut CommandIDs: Vec<String> = Vec::new();

		let _ =
			self.command_registrations.scan::<String, ()>(.., |ID, Owners| {
				if Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
					CommandIDs.push(ID.clone());
				}

				std::ops::ControlFlow::Continue(())
			});

		for ID in CommandIDs {
			// Prune only this extension; another extension that registered the
			// same command id stays routable and keeps its local marker.
			let Remaining: Vec<String> = self
				.command_registrations
				.get_cloned(&ID)
				.unwrap_or_default()
				.into_iter()
				.filter(|Owner| Owner.as_str() != extension_id)
				.collect();

			if Remaining.is_empty() {
				let _ = self.command_registrations.remove(&ID);

				let _ = self.api.commands.UnregisterCommand(&ID);
			} else {
				let _ = self.command_registrations.insert(ID, Remaining);
			}

			Removed += 1;
		}

		let mut TextIDs: Vec<String> = Vec::new();

		let _ = self.text_editor_command_registrations.scan::<String, ()>(
			..,
			|ID, Owners| {
				if Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
					TextIDs.push(ID.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		for ID in TextIDs {
			let Remaining: Vec<String> = self
				.text_editor_command_registrations
				.get_cloned(&ID)
				.unwrap_or_default()
				.into_iter()
				.filter(|Owner| Owner.as_str() != extension_id)
				.collect();

			if Remaining.is_empty() {
				let _ = self.text_editor_command_registrations.remove(&ID);

				let _ = self.api.commands.UnregisterCommand(&ID);
			} else {
				let _ = self
					.text_editor_command_registrations
					.insert(ID, Remaining);
			}

			Removed += 1;
		}

		let mut HandleKeys: Vec<String> = Vec::new();

		let _ = self.handles.scan::<String, ()>(.., |Handle, Record| {
			if Record.extension_id.as_str() == extension_id {
				HandleKeys.push(Handle.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for Handle in HandleKeys {
			if self.DisposeHandle(&Handle) {
				Removed += 1;
			}
		}

		Removed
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
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
