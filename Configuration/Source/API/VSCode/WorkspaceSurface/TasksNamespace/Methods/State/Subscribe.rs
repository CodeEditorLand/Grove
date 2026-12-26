//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::State::Subscribe: Register one `tasks.<event>` subscription
//!
//! ## Contract
//!
//! - Register one `tasks.<event>` subscription.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register one `tasks.<event>` subscription.
	pub(in crate::API::VSCode::WorkspaceSurface::TasksNamespace) fn Subscribe(
		&self,

		Event:&str,
	) -> Disposable {
		let Method = format!("tasks.{}", Event);

		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"taskEvent",

			Event,

			"",

			&Method,

			"tasks.unregisterEvent",

			"TasksNamespace",

			"subscribed to task event",

			"unsubscribed from task event",
		)
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		WorkspaceSurface::TasksNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
