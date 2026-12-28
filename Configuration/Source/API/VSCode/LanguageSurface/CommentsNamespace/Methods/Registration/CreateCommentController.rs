//! # API::VSCode::LanguageSurface::CommentsNamespace::Methods::Registration::CreateCommentController: Create a comment controller with `ID` and `Label`; returns a
//!
//! ## Contract
//!
//! - Create a comment controller with `ID` and `Label`; returns a.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create a comment controller with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards the disposal.
	pub fn CreateCommentController(&self, ID:&str, Label:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"comments",

			ID,

			Label,

			"comments.createCommentController",

			"comments.disposeCommentController",

			"CommentsNamespace",

			"created comment controller",

			"disposed comment controller",
		)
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
		LanguageSurface::CommentsNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
