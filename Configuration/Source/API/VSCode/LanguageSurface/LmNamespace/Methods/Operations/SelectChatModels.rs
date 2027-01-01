//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::SelectChatModels: Select chat models matching `Selector`
//!
//! ## Contract
//!
//! - Select chat models matching `Selector`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Select chat models matching `Selector`.
	pub async fn SelectChatModels(
		&self,

		Selector:serde_json::Value,
	) -> Result<Vec<serde_json::Value>, String> {
		match self
			.Request(
				"lm:selectChatModels",

				serde_json::json!({ "selector": Selector }),
			)
			.await?
		{
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("models")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			serde_json::Value::Null => Ok(Vec::new()),

			Other => {
				Err(format!(
					"lm:selectChatModels: unexpected reply shape {}",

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
