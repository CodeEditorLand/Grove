//! # API::VSCode::WindowSurface::ChatNamespace::Methods::Registration::CreateChatParticipant: Create a chat participant (VS Code spelling)
//!
//! ## Contract
//!
//! - Create a chat participant (VS Code spelling).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a chat participant (VS Code spelling).
	pub fn CreateChatParticipant(&self, ID:&str, Label:&str) -> Disposable {
		self.RegisterChatParticipant(ID, Label)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WindowSurface::ChatNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
