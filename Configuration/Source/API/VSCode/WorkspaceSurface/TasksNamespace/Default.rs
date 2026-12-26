//! # API::VSCode::WorkspaceSurface::TasksNamespace::Default: default namespace
//!
//! ## Contract
//!
//! - default namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for Struct {

	fn default() -> Self { Self::new() }
}

use std::sync::{Arc, RwLock};

use serde_json;

use super::Struct;

use crate::{
	API::VSCode::Contract::{
		Disposable::Struct as Disposable,
		ProviderStore::Struct as ProviderStore,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
