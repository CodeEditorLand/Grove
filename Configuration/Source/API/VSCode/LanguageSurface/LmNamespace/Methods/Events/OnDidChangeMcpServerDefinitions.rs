//! # API::VSCode::LanguageSurface::LmNamespace::Methods::Events::OnDidChangeMcpServerDefinitions: Subscribe to MCP server definition changes
//!
//! ## Contract
//!
//! - Subscribe to MCP server definition changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::LanguageSurface::LmNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Subscribe to MCP server definition changes.
	pub fn OnDidChangeMcpServerDefinitions(&self) -> Disposable {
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
