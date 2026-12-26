//! # VSCode::CommandSurface::CommandNamespace::Methods::Registration::RegisterHostTextEditorCommand: Register an editor command whose implementation lives in the host
//!
//! ## Contract
//!
//! - Register an editor command whose implementation lives in the host.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register an editor command whose implementation lives in the host
	/// bridge's extension guest.
	pub fn RegisterHostTextEditorCommand(
		&self,

		command_id:String,
	) -> Result<Command, String> {
		self.InsertHostCommand(command_id, "commands:registerTextEditorCommand")
	}
}

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::{
		Contract::Command::Struct as Command,
		Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
};
