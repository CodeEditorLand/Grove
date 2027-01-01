//! # Transport::Factory::CreateWebSocketTransport: build a Mist transport
//!
//! ## Contract
//!
//! - `Fn(Address: &str) -> Result<Strategy::Transport>` (feature `websocket`):
//!   builds an unconnected Mist transport.
//!
//! ## Limits
//!
//! - The returned transport must be connected with `.connect().await` before
//!   use.
//! - Without the `websocket` feature the function does not exist.

/// Creates a WebSocket transport connecting to the Mist server at `address`.
///
/// Requires the `websocket` cargo feature. The returned transport must be
/// connected with `.connect().await` before use.
#[cfg(feature = "websocket")]
pub fn Fn(Address:&str) -> Result<Transport> {

	Ok(Transport::WebSocket(MistTransport::websocket::MistTransport::New(
		Address,
	)))
}

use anyhow::Result;

use crate::Transport::Strategy::Transport::StrategyTransport as Transport;

#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport;
