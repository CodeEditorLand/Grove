//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session::GetBridgeCommands: Commands registered through the bridge, sorted by id
//!
//! ## Contract
//!
//! - Commands registered through the bridge, sorted by id.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Commands registered through the bridge, sorted by id.
	pub fn GetBridgeCommands(&self) -> Vec<String> {
		let mut IDs:Vec<String> = Vec::new();

		let _ = self.command_registrations.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		let _ = self.text_editor_command_registrations.scan::<String, ()>(
			..,

			|ID, _| {
				IDs.push(ID.clone());

				std::ops::ControlFlow::Continue(())
			},
		);

		IDs.sort();

		IDs.dedup();

		IDs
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
