//! # VSCode::ExtensionSurface::Environment::Methods::Clipboard::ReadClipboardText: Alias for [`Self::ClipboardReadText`]
//!
//! ## Contract
//!
//! - Alias for [`Self::ClipboardReadText`].
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {

	/// Alias for [`Self::ClipboardReadText`].
	pub async fn ReadClipboardText(&self) -> Result<Option<String>, String> {
		self.ClipboardReadText().await
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
