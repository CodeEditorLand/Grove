//! # VSCode::ExtensionSurface::Environment::Methods::External::AsExternalURI: Resolve a URI to a form that is accessible externally
//!
//! ## Contract
//!
//! - Resolve a URI to a form that is accessible externally.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Resolve a URI to a form that is accessible externally.
	pub async fn AsExternalURI(&self, uri:String) -> Result<String, String> {
		match self
			.Request(
				"env:asExternalUri",

				// Mountain's `env:asExternalUri` handler reads argument 0 as
				// a URI string.
				serde_json::json!(uri.clone()),
			)
			.await?
		{
			Some(serde_json::Value::String(Resolved)) => Ok(Resolved),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("uri")
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.unwrap_or_else(|| {
						let Authority = Object
							.get("authority")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("");

						let Path = Object
							.get("path")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("/");

						let Query = Object
							.get("query")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("");

						let Fragment = Object
							.get("fragment")
							.and_then(serde_json::Value::as_str)
							.unwrap_or("");

						let mut Resolved = format!(
							"{}://{}{}",

							Object
								.get("scheme")
								.and_then(serde_json::Value::as_str)
								.unwrap_or("file"),

							Authority,

							Path
						);

						if !Query.is_empty() {
							Resolved.push('?');

							Resolved.push_str(Query);
						}

						if !Fragment.is_empty() {
							Resolved.push('#');

							Resolved.push_str(Fragment);
						}

						Resolved
					}))
			},

			_ => Ok(uri),
		}
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
