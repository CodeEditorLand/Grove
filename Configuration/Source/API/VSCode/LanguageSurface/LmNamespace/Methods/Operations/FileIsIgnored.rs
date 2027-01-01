//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::FileIsIgnored: Ask the host whether a file is ignored for language-model purposes
//!
//! ## Contract
//!
//! - Ask the host whether a file is ignored for language-model purposes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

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

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		LanguageSurface::LmNamespace::LanguageSurfaceLmNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
