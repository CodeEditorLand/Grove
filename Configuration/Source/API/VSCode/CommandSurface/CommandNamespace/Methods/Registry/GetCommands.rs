//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::GetCommands: Return the locally registered command ids, sorted
//!
//! ## Contract
//!
//! - Return the locally registered command ids, sorted.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {

	/// Return the locally registered command ids, sorted.
	pub fn GetCommands(&self) -> Vec<String> {
		let mut IDs:Vec<String> = self
			.commands
			.range_cloned::<String, _>(..)
			.map(|(ID, _)| ID)
			.collect();

		IDs.sort();

		IDs
	}
}

use std::{fmt, sync::Arc};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::{
		Contract::Command::ContractCommandRow as Command,
		CommandSurfaceCommandNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
