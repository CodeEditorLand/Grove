//! # VSCode::CommandSurface::CommandNamespace::Methods::Construction::New: Create a new CommandNamespace instance
//!
//! ## Contract
//!
//! - Create a new CommandNamespace instance.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::CommandNamespace::Struct;

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Struct {
	/// Create a new CommandNamespace instance
	pub fn new() -> Self {
		Self { commands:Arc::new(RwLock::new(HashMap::new())), transport:None }
	}
}
