//! # VSCode::CommandSurface::CommandNamespace::Methods::Construction::New: Create a new CommandNamespace instance
//!
//! ## Contract
//!
//! - Create a new CommandNamespace instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {

	/// Create a new CommandNamespace instance
	pub fn new() -> Self {
		Self { commands:Arc::new(BBTreeMap::new()), transport:None }
	}
}

use std::{fmt, sync::Arc};

use bbtree::BBTreeMap;

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::CommandSurfaceCommandNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
