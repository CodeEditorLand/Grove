//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterMCPServerDefinitionProvider: Register an MCP server definition provider
//!
//! ## Contract
//!
//! - Register an MCP server definition provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Register an MCP server definition provider.
	pub fn RegisterMCPServerDefinitionProvider(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmMCPProvider",

			ID,

			"",

			"lm.registerMcpServerDefinitionProvider",

			"lm.unregisterMcpServerDefinitionProvider",

			"LmNamespace",

			"registered mcp server definition provider",

			"unregistered mcp server definition provider",
		)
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
