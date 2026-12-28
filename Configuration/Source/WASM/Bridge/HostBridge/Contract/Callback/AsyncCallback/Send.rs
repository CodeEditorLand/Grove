//! # WASM::Bridge::HostBridge::Contract::Callback::AsyncCallback::Send: send a response
//!
//! ## Contract
//!
//! - `Struct::send(<HostResponse>) -> Result<()>`: sends the response through
//!   the callback; returns `BridgeClosed` when the response sender was already
//!   taken or its receiver has been dropped.
//!
//! ## Limits
//!
//! - Single use: the sender is taken on the first `send`.

impl Struct {

	/// Send response through the callback
	///
	/// # Errors
	///
	/// Returns `BridgeClosed` when the response sender was already taken or
	/// its receiver has been dropped.
	pub async fn send(self, response:HostResponse) -> Result<()> {
		let mut sender_opt = self.sender.lock().await;

		match sender_opt.take() {
			Some(sender) => {
				sender.send(response).map_err(|_| BridgeError::BridgeClosed)?;

				Ok(())
			},

			None => Err(BridgeError::BridgeClosed.into()),
		}
	}
}

use anyhow::Result;

use super::Struct;

use crate::WASM::Bridge::HostBridge::Contract::{
	Error::BridgeError::Enum as BridgeError,
	Message::HostResponse::Struct as HostResponse,
};
