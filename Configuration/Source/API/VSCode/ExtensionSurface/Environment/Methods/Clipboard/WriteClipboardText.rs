//! # VSCode::ExtensionSurface::Environment::Methods::Clipboard::WriteClipboardText: Alias for [`Self::ClipboardWriteText`]
//!
//! ## Contract
//!
//! - Alias for [`Self::ClipboardWriteText`].
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Alias for [`Self::ClipboardWriteText`].
	pub async fn WriteClipboardText(&self, text:String) -> Result<(), String> {
		self.ClipboardWriteText(text).await
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
