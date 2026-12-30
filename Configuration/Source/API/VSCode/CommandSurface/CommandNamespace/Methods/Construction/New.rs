//! # VSCode::CommandSurface::CommandNamespace::Methods::Construction::New: Create a new CommandNamespace instance
//!
//! ## Contract
//!
//! - Create a new CommandNamespace instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a new CommandNamespace instance
	pub fn new() -> Self {
		Self { commands:Arc::new(BBTreeMap::new()), transport:None }
	}
}

use std::{fmt, sync::Arc};

use bbtree::BBTreeMap;

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::Struct,
	Transport::Strategy::Transport::Enum as Transport,
};
