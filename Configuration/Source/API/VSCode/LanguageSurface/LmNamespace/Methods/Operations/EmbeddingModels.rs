//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::EmbeddingModels: List the embedding models available to the host
//!
//! ## Contract
//!
//! - List the embedding models available to the host.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// List the embedding models available to the host.
	pub async fn EmbeddingModels(
		&self,
	) -> Result<Vec<serde_json::Value>, String> {
		match self.Request("lm:embeddingModels", serde_json::json!({})).await? {
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("models")
					.or_else(|| Object.get("embeddingModels"))
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			serde_json::Value::Null => Ok(Vec::new()),

			Other => {
				Err(format!(
					"lm:embeddingModels: unexpected reply shape {}",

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
