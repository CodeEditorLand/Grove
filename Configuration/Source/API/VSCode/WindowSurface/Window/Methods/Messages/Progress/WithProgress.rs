//! # VSCode::WindowSurface::Window::Methods::Messages::Progress::WithProgress: Forward one `window:withProgress` notification
//!
//! ## Contract
//!
//! - Forward one `window:withProgress` notification.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::Window::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
use crate::API::VSCode::{
	Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore, Registration},
	WindowSurface::{
		OutputChannel::Struct as OutputChannel,
		TerminalNamespace::Struct as TerminalNamespace,
		WebviewNamespace::Struct as WebviewNamespace,
	},
};

impl Struct {
	/// Forward one `window:withProgress` notification.
	pub fn WithProgress(
		&self,

		options:serde_json::Value,
	) -> Result<(), String> {
		self.Notify(
			"window:withProgress",
			serde_json::json!({ "options": options }),
		);

		Ok(())
	}
}
