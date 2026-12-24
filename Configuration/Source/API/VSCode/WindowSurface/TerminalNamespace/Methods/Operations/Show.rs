//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Operations::Show: Show a terminal handle, updating local state and forwarding
//!
//! ## Contract
//!
//! - Show a terminal handle, updating local state and forwarding.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::TerminalNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Show a terminal handle, updating local state and forwarding
	/// `terminal:show` when a transport is wired.
	pub async fn Show(
		&self,

		handle:u32,

		preserve_focus:bool,
	) -> Result<(), String> {
		self.UpdateLocalTerminal(handle, |Object| {
			let _ =
				Object.insert("visible".to_string(), serde_json::json!(true));
		});

		if self.transport.is_some() {
			self.Request(
				"terminal:show",
				serde_json::json!([handle, preserve_focus]),
			)
			.await?;
		}

		Ok(())
	}
}
