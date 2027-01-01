//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Events::OnDidChangeMCPServerDefinitions: Subscribe to MCP server definition changes
//!
//! ## Contract
//!
//! - Subscribe to MCP server definition changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceLmNamespace {

	/// Subscribe to MCP server definition changes.
	pub fn OnDidChangeMCPServerDefinitions(&self) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"lmEvent",

			"onDidChangeMcpServerDefinitions",

			"",

			"lm.onDidChangeMcpServerDefinitions",

			"lm.unregisterOnDidChangeMcpServerDefinitions",

			"LmNamespace",

			"subscribed to mcp server definition changes",

			"unsubscribed from mcp server definition changes",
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
