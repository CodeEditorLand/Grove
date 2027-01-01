//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::Tools: List the available language-model tools
//!
//! ## Contract
//!
//! - List the available language-model tools.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// List the available language-model tools.
	pub async fn Tools(&self) -> Result<Vec<serde_json::Value>, String> {
		match self.Request("lm:tools", serde_json::json!({})).await? {
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("tools")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			serde_json::Value::Null => Ok(Vec::new()),

			Other => Err(format!("lm:tools: unexpected reply shape {}", Other)),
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
