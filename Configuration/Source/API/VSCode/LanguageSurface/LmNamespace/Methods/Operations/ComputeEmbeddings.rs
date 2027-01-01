//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::ComputeEmbeddings: Compute embeddings through the host
//!
//! ## Contract
//!
//! - Compute embeddings through the host.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Compute embeddings through the host.
	pub async fn ComputeEmbeddings(
		&self,

		Input:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		match self
			.Request(
				"lm:computeEmbeddings",

				serde_json::json!({ "input": Input }),
			)
			.await?
		{
			serde_json::Value::Null => Ok(serde_json::Value::Null),

			Value => Ok(Value),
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
