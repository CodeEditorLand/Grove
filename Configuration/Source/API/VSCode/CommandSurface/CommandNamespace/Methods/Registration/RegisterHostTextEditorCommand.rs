//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration::RegisterHostTextEditorCommand: register an editor command whose implementation lives in the host bridge's extension guest
//!
//! ## Contract
//!
//! - register an editor command whose implementation lives in the host
//!   bridge's extension guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {
	/// Register an editor command whose implementation lives in the host
	/// bridge's extension guest.
	pub fn RegisterHostTextEditorCommand(
		&self,

		command_id: String,
	) -> Result<Command, String> {
		self.InsertHostCommand(command_id, "commands:registerTextEditorCommand")
	}
}

use std::{
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::{
		CommandSurfaceCommandNamespace,
		Contract::Command::ContractCommandRow as Command,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
