//! # VSCode::ExtensionSurface::Environment::Methods::Clipboard::ClipboardReadText: Read the system clipboard as text
//!
//! ## Contract
//!
//! - Read the system clipboard as text.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Read the system clipboard as text.
	pub async fn ClipboardReadText(&self) -> Result<Option<String>, String> {
		match self
			.Request("nativeHost:readClipboardText", serde_json::json!({}))
			.await?
		{
			Some(serde_json::Value::String(Text)) => Ok(Some(Text)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("text")
					.or_else(|| Object.get("value"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => Ok(None),
		}
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
