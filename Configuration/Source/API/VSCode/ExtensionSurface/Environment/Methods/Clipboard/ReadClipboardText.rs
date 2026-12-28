//! # VSCode::ExtensionSurface::Environment::Methods::Clipboard::ReadClipboardText: Alias for [`Self::ClipboardReadText`]
//!
//! ## Contract
//!
//! - Alias for [`Self::ClipboardReadText`].
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Alias for [`Self::ClipboardReadText`].
	pub async fn ReadClipboardText(&self) -> Result<Option<String>, String> {
		self.ClipboardReadText().await
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
