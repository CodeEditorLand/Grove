//! # Transport::Factory::CreateIPCTransport: build an IPC transport
//!
//! ## Contract
//!
//! - `Fn() -> Result<Strategy::Transport>`: builds an IPC transport at the
//!   platform default socket or pipe.
//! - Refuses an IPC construction the child constructor rejects (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not connect the transport.

/// Creates an IPC transport using the default socket/pipe path.
///
/// # Errors
///
/// Propagates any error from `IPCTransport::ChannelIPCTransport::New`, which fails on
/// platforms that are neither Unix nor Windows.
pub fn Fn() -> Result<Transport> {

	Ok(Transport::IPC(IPCTransport::ChannelIPCTransport::New()?))
}

use anyhow::Result;

use crate::Transport::{
	Channel::IPCTransport,
	Strategy::Transport::StrategyTransport as Transport,
};
