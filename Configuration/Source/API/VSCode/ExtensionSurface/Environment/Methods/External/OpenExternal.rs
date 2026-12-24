//! # VSCode::ExtensionSurface::Environment::Methods::External::OpenExternal: Open a URI with the host's default application
//!
//! ## Contract
//!
//! - Open a URI with the host's default application.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Open a URI with the host's default application.
	pub async fn OpenExternal(&self, uri:String) -> Result<bool, String> {
		match self
			.Request(
				"nativeHost:openExternal",
				serde_json::json!({ "url": uri }),
			)
			.await?
		{
			Some(serde_json::Value::Bool(Opened)) => Ok(Opened),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("success")
					.or_else(|| Object.get("opened"))
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false))
			},

			_ => Ok(false),
		}
	}
}

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
