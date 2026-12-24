//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::ComputeEmbeddings: Compute embeddings through the host
//!
//! ## Contract
//!
//! - Compute embeddings through the host.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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

use crate::API::VSCode::LanguageSurface::LmNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
