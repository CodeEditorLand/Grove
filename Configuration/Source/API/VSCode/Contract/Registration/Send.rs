//! # VSCode::Contract::Registration::Send: send one notification
//!
//! ## Contract
//!
//! - `Fn(Transport, Method, Parameters)`: spawns one `SendNoResponse` JSON
//!   notification without blocking the caller.
//!
//! ## Limits
//!
//! - Serialization failures and a missing Tokio runtime are ignored.

/// Send one notification without blocking the caller.
pub(super) fn Fn(
	Transport: &Arc<Transport>,

	Method: &str,

	Parameters: serde_json::Value,
) {
	let Notification =
		serde_json::json!({ "method": Method, "parameters": Parameters });

	if let Ok(Bytes) = serde_json::to_vec(&Notification) {
		let TransportClone = Arc::clone(Transport);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			},
		);
	}
}

use std::sync::Arc;

use crate::Transport::Strategy::Transport::StrategyTransport as Transport;
