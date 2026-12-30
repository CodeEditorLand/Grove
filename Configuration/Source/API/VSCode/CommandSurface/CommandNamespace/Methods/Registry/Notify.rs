//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::Notify: Forward one fire-and-forget `commands.*` notification
//!
//! ## Contract
//!
//! - Forward one fire-and-forget `commands.*` notification.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Forward one fire-and-forget `commands.*` notification.
	pub(in crate::API::VSCode::CommandSurface::CommandNamespace) fn Notify(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) {
		let Some(Transport) = &self.transport else {
			return;
		};

		let Message = serde_json::json!({
			"method": method,
			"parameters": parameters,
		});

		let Ok(Bytes) = serde_json::to_vec(&Message) else {
			return;
		};

		let TransportClone = Arc::clone(Transport);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			});
		}
	}
}

use std::{
	collections::HashMap,
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::Struct,
	Transport::Strategy::Transport::Enum as Transport,
};
