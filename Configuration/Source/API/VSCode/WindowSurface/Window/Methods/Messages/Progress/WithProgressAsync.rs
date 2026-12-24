//! # VSCode::WindowSurface::Window::Methods::Messages::Progress::WithProgressAsync: Begin a host progress report and return `{ id }`
//!
//! ## Contract
//!
//! - Begin a host progress report and return `{ id }`.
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
	/// Begin a host progress report and return `{ id }`.
	///
	/// Sends `progress:begin` with the positional
	/// `[location, title, cancellable]` shape Mountain's handler reads and
	/// returns the minted progress id. The id is what
	/// `ReportProgress`/`EndProgress` address.
	pub async fn WithProgressAsync(
		&self,

		options:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		let Object = options.as_object();

		let Location = Object
			.and_then(|Object| Object.get("location"))
			.and_then(serde_json::Value::as_str)
			.unwrap_or("notification");

		let Title = Object
			.and_then(|Object| Object.get("title"))
			.and_then(serde_json::Value::as_str)
			.unwrap_or("");

		let Cancellable = Object
			.and_then(|Object| Object.get("cancellable"))
			.and_then(serde_json::Value::as_bool)
			.unwrap_or(false);

		let Reply = self
			.Request(
				"progress:begin",
				serde_json::json!([Location, Title, Cancellable]),
			)
			.await?;

		let ID = match Reply {
			Some(serde_json::Value::String(ID)) => ID,

			Some(serde_json::Value::Object(Object)) => {
				Object
					.get("id")
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.unwrap_or_else(|| {
						format!("progress-{}", uuid::Uuid::new_v4())
					})
			},

			_ => format!("progress-{}", uuid::Uuid::new_v4()),
		};

		Ok(serde_json::json!({
			"cancellable": Cancellable,
			"id": ID,
			"location": Location,
			"title": Title,
		}))
	}
}
