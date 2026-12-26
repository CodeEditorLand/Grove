//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Registration::RegisterMCPServerDefinitionProvider: Register an MCP server definition provider
//!
//! ## Contract
//!
//! - Register an MCP server definition provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register an MCP server definition provider.
	pub fn RegisterMCPServerDefinitionProvider(&self, ID:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmMcpProvider",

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
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		LanguageSurface::LmNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
