//! # VSCode::CommandSurface::CommandNamespace::Methods::Registry::Notify: Forward one fire-and-forget `commands.*` notification
//!
//! ## Contract
//!
//! - Forward one fire-and-forget `commands.*` notification.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceCommandNamespace {
	/// Forward one fire-and-forget `commands.*` notification.
	pub(in crate::API::VSCode::CommandSurface::CommandNamespace) fn Notify(
		&self,

		method: &str,

		parameters: serde_json::Value,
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

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			},
		);
	}
}

use std::{
	fmt,
	sync::{Arc, RwLock},
};

use serde_json;

use crate::{
	API::VSCode::CommandSurface::CommandNamespace::CommandSurfaceCommandNamespace,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
