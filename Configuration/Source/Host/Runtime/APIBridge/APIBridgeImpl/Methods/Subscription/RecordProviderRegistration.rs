//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::RecordProviderRegistration: Record one extension's provider registration for callback routing
//!
//! ## Contract
//!
//! - Record one extension's provider registration for callback routing.
//!   `method:id` maps to the ordered list of registering extensions; the
//!   extension is appended once (the most recent registrant is routed first)
//!   and re-recording the same extension under the same key is a no-op, so one
//!   unregister removes that extension's route completely.
//!
//! ## Limits
//!
//! - The list holds each extension once per key: two providers from the same
//!   extension that derive the same key share one routing entry.

impl Struct {

	/// Record one extension's provider registration for callback routing.
	pub(in crate::Host::Runtime::APIBridge) fn RecordProviderRegistration(
		&self,

		extension_id:&str,

		method:&str,

		id:&str,
	) {
		let Key = format!("{}:{}", method, id);

		let mut Owners =
			self.provider_registrations.get_cloned(&Key).unwrap_or_default();

		if Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
			// Re-recording the same registration must not duplicate the
			// routing entry: removing it once has to remove it completely.
			return;
		}

		Owners.push(extension_id.to_string());

		let _ = self.provider_registrations.insert(Key, Owners);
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
