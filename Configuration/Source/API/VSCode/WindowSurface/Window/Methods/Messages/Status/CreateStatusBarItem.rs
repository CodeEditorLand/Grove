//! # VSCode::WindowSurface::Window::Methods::Messages::Status::CreateStatusBarItem: Create a status-bar item, forwarding the request when wired
//!
//! ## Contract
//!
//! - Create a status-bar item, forwarding the request when wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a status-bar item, forwarding the request when wired.
	pub async fn CreateStatusBarItem(
		&self,

		alignment:Option<String>,

		priority:Option<f64>,
	) -> Result<serde_json::Value, String> {
		let reply = self
			.Request(
				"window:createStatusBarItem",

				serde_json::json!({
					"alignment": alignment.clone(),
					"priority": priority,
				}),
			)
			.await?;

		Ok(reply.unwrap_or_else(|| {
			serde_json::json!({
				"alignment": alignment.unwrap_or_else(|| "left".to_string()),
				"id": format!("status-{}", Hosted::Identity::UUID::Mint()),
				"priority": priority,
			})
		}))
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::Struct as OutputChannel,
			TerminalNamespace::Struct as TerminalNamespace,
			WebviewNamespace::Struct as WebviewNamespace,
			Window::Struct,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
};
