//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::MCPServerDefinitions: List the MCP server definitions published to the host
//!
//! ## Contract
//!
//! - List the MCP server definitions published to the host.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// List the MCP server definitions published to the host.
	pub async fn MCPServerDefinitions(
		&self,
	) -> Result<Vec<serde_json::Value>, String> {
		match self
			.Request("lm:mcpServerDefinitions", serde_json::json!({}))
			.await?
		{
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("servers")
					.or_else(|| Object.get("definitions"))
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			serde_json::Value::Null => Ok(Vec::new()),

			Other => {
				Err(format!(
					"lm:mcpServerDefinitions: unexpected reply shape {}",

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
