//! # VSCode::CommandSurface::DebugNamespace::Methods::Transport::Forward: Forward one `method` notification with `Key`/`Value` parameters
//!
//! ## Contract
//!
//! - Forward one `method` notification with `Key`/`Value` parameters.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Forward one `method` notification with `Key`/`Value` parameters.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) fn Forward(
		&self,

		Method:&str,

		Key:&str,

		Value:serde_json::Value,
	) -> Result<(), String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", Method));
		};

		let mut Parameters = serde_json::Map::new();

		let _ = Parameters.insert(Key.to_string(), Value);

		let _ = Parameters.insert(
			"extension_id".to_string(),
			serde_json::json!("grove-extension"),
		);

		let Notification = serde_json::json!({
			"method": Method,
			"parameters": Parameters,
		});

		let Bytes = serde_json::to_vec(&Notification)
			.map_err(|e| format!("{} serialise: {}", Method, e))?;

		let TransportClone = Arc::clone(Transport);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			});
		}

		Ok(())
	}
}

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
