//! # WASM::Bridge::HostBridge::Contract::Callback::AsyncCallback: async response callback
//!
//! ## Contract
//!
//! - `CallbackAsyncCallback`: a oneshot response sender and the correlating
//!   message id.
//! - `Debug` prints `AsyncCallback { message_id }`.
//! - `send(<HostResponse>) -> Result<()>`: sends the response through the
//!   callback; returns `BridgeClosed` when the sender was taken or its receiver
//!   was dropped.
//!
//! ## Limits
//!
//! - Single use: the sender is taken on the first `send`.

pub mod Debug;

pub mod Send;

/// Callback for async function responses
#[derive(Clone)]
pub struct CallbackAsyncCallback {
	/// Sender for transmitting the response
	pub(in crate::WASM::Bridge::HostBridge) sender: Arc<
		tokio::sync::Mutex<Option<tokio::sync::oneshot::Sender<HostResponse>>>,
	>,

	/// Message ID for correlation
	pub(in crate::WASM::Bridge::HostBridge) message_id: String,
}

use std::sync::Arc;

use crate::WASM::Bridge::HostBridge::Contract::Message::HostResponse::MessageHostResponse as HostResponse;
