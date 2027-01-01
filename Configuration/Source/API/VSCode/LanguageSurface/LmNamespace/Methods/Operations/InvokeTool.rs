//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Operations::InvokeTool: Invoke a language-model tool
//!
//! ## Contract
//!
//! - Invoke a language-model tool.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Invoke a language-model tool.
	pub async fn InvokeTool(
		&self,

		Name:&str,

		Input:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		self.Request(
			"lm:invokeTool",

			serde_json::json!({ "input": Input, "name": Name }),
		)
		.await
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
