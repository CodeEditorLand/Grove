//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::GetCommands: Return the locally registered command ids, sorted
//!
//! ## Contract
//!
//! - Return the locally registered command ids, sorted.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Return the locally registered command ids, sorted.
	pub fn GetCommands(&self) -> Vec<String> {
		let mut IDs:Vec<String> = self
			.commands
			.read()
			.map(|Commands| Commands.keys().cloned().collect())
			.unwrap_or_default();

		IDs.sort();

		IDs
	}
}

use crate::API::VSCode::CommandSurface::CommandNamespace::Struct;

use crate::API::VSCode::CommandSurface::CommandNamespace::Contract::Command::Struct as Command;

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
