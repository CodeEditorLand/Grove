//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::GetMethods: Get registered API methods
//!
//! ## Contract
//!
//! - Get registered API methods.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get registered API methods
	pub async fn GetMethods(&self) -> Vec<APIMethodInfo> {
		let mut Methods = Vec::new();

		let _ = self.api_methods.scan::<String, ()>(.., |_, m| {
			Methods.push(APIMethodInfo {
				builtin:m.builtin.clone(),

				call_count:m.call_count,

				description:m.description.clone(),

				handler:m.handler.clone(),

				is_async:m.is_async,

				name:m.name.clone(),

				parameters:m.parameters.clone(),

				returns:m.returns.clone(),

				total_time_us:m.total_time_us,
			});

			std::ops::ControlFlow::Continue(())
		});

		Methods
	}
}

use crate::Host::Runtime::APIBridge::APIBridgeImpl::Struct;

use crate::Host::Runtime::APIBridge::Contract::APIMethodInfo::Struct as APIMethodInfo;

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
