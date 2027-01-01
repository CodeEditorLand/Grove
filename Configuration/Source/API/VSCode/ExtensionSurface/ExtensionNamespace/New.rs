//! # VSCode::ExtensionSurface::ExtensionNamespace::New: an empty namespace
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: builds a namespace with an empty registry and no
//!   transport.
//!
//! ## Limits
//!
//! - Does not discover or load extensions.

impl ExtensionSurfaceExtensionNamespace {
	/// Create a new ExtensionNamespace instance
	pub fn new() -> Self {
		Self {
			extensions: Arc::new(RwLock::new(BBTreeMap::new())),

			store: Arc::new(ProviderStore::default()),

			transport: None,
		}
	}
}

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;

use super::ExtensionSurfaceExtensionNamespace;
use crate::API::VSCode::Contract::ProviderStore::ContractProviderStore as ProviderStore;
