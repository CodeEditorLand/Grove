//! # API::VSCode::LanguageSurface::CommentsNamespace::Methods::Registration::CreateCommentController: create a comment controller with `ID` and `Label`; returns a `Disposable` that removes the registration and forwards the disposal
//!
//! ## Contract
//!
//! - create a comment controller with `ID` and `Label`; returns a
//!   `Disposable` that removes the registration and forwards the disposal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl LanguageSurfaceCommentsNamespace {
	/// Create a comment controller with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards the disposal.
	pub fn CreateCommentController(&self, ID: &str, Label: &str) -> Disposable {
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
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		LanguageSurface::CommentsNamespace::LanguageSurfaceCommentsNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
