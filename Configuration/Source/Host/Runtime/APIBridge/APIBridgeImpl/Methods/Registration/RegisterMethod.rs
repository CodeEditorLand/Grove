//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::RegisterMethod: Register a custom API method
//!
//! ## Contract
//!
//! - Register a custom API method.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a custom API method
	pub async fn RegisterMethod(
		&self,

		name:&str,

		description:&str,

		parameters:Option<serde_json::Value>,

		returns:Option<serde_json::Value>,

		is_async:bool,

		handler:Option<
			Arc<
				dyn Fn(&str, &[serde_json::Value]) -> Result<serde_json::Value>
					+ Send
					+ Sync,

			>,

		>,
	) -> Result<()> {
		if self.api_methods.contains_key(name) {
			dev_log!(
				"extensions",

				"warn: API method already registered: {}",

				name
			);
		}

		let _ = self.api_methods.insert(
			name.to_string(),

			APIMethodInfo {
				builtin:None,

				call_count:0,

				description:Cow::Owned(description.to_string()),

				handler,

				is_async,

				name:Cow::Owned(name.to_string()),

				parameters,

				returns,

				total_time_us:0,
			},
		);

		dev_log!("extensions", "Registered API method: {}", name);

		Ok(())
	}
}

use std::{borrow::Cow, sync::Arc};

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
	Host::Runtime::APIBridge::{
		APIBridgeImpl::Struct,
		Contract::APIMethodInfo::Struct as APIMethodInfo,
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
