//! # VSCode::ExtensionSurface::ExtensionNamespace::NewWithTransport: a wired namespace
//!
//! ## Contract
//!
//! - `Struct::NewWithTransport(<Transport>) -> Self`: builds a namespace with
//!   an empty registry wired to a Mountain transport.
//!
//! ## Limits
//!
//! - Does not connect the transport.

impl ExtensionSurfaceExtensionNamespace {
	/// Create an ExtensionNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport: Arc<Transport>) -> Self {
		Self {
			extensions: Arc::new(RwLock::new(BBTreeMap::new())),

			store: Arc::new(ProviderStore::default()),

			transport: Some(transport),
		}
	}
}

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;

use super::ExtensionSurfaceExtensionNamespace;
use crate::{
	API::VSCode::Contract::ProviderStore::ContractProviderStore as ProviderStore,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
