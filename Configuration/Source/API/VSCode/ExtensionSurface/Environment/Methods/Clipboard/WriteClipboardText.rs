//! # VSCode::ExtensionSurface::Environment::Methods::Clipboard::WriteClipboardText: Alias for [`Self::ClipboardWriteText`]
//!
//! ## Contract
//!
//! - Alias for [`Self::ClipboardWriteText`].
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Alias for [`Self::ClipboardWriteText`].
	pub async fn WriteClipboardText(&self, text:String) -> Result<(), String> {
		self.ClipboardWriteText(text).await
	}
}
