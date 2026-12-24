//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::FileIsIgnored: Ask the host whether a file is ignored for language-model purposes
//!
//! ## Contract
//!
//! - Ask the host whether a file is ignored for language-model purposes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::LanguageSurface::LmNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Ask the host whether a file is ignored for language-model purposes.
	pub async fn FileIsIgnored(&self, URI:&str) -> Result<bool, String> {
		match self
			.Request("lm:fileIsIgnored", serde_json::json!({ "uri": URI }))
			.await?
		{
			serde_json::Value::Bool(Ignored) => Ok(Ignored),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("ignored")
					.or_else(|| Object.get("isIgnored"))
					.and_then(serde_json::Value::as_bool)
					.unwrap_or(false))
			},

			serde_json::Value::Null => Ok(false),

			Other => {
				Err(format!(
					"lm:fileIsIgnored: unexpected reply shape {}",
					Other
				))
			},
		}
	}
}
