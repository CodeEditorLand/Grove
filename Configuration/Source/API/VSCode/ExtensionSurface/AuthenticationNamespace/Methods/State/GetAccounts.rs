//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::State::GetAccounts: Get the accounts known for `ProviderID`
//!
//! ## Contract
//!
//! - Get the accounts known for `ProviderID`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceAuthenticationNamespace {

	/// Get the accounts known for `ProviderID`.
	pub async fn GetAccounts(
		&self,

		ProviderID:&str,
	) -> Result<Vec<serde_json::Value>, String> {
		match self
			.Request(
				"authentication:getAccounts",

				serde_json::json!({ "providerId": ProviderID }),
			)
			.await?
		{
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("accounts")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			serde_json::Value::Null => Ok(Vec::new()),

			Other => {
				Err(format!(
					"authentication:getAccounts: unexpected reply shape {}",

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
		ExtensionSurface::AuthenticationNamespace::ExtensionSurfaceAuthenticationNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
