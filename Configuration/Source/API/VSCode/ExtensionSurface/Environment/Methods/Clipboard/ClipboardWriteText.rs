//! # VSCode::ExtensionSurface::Environment::Methods::Clipboard::ClipboardWriteText: Write text to the system clipboard
//!
//! ## Contract
//!
//! - Write text to the system clipboard.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Write text to the system clipboard.
	pub async fn ClipboardWriteText(&self, text:String) -> Result<(), String> {
		if self.transport.is_none() {
			return Err("nativeHost:writeClipboardText requires a transport"
				.to_string());
		}

		self.Request(
			"nativeHost:writeClipboardText",

			// Mountain's `ClipboardText::Write` reads argument 0 as a string,
			// so the text itself is the parameter value.
			serde_json::json!(text),
		)
		.await?;

		Ok(())
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
