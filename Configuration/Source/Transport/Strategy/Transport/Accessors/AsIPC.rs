//! # Transport::Strategy::Transport::Accessors::AsIPC: IPC variant accessor
//!
//! ## Contract
//!
//! - `Enum::AsIPC(&self) -> Option<&IPCTransport>`: returns the IPC transport
//!   when this is the IPC variant.
//!
//! ## Limits
//!
//! - Returns `None` for every other variant.

impl StrategyTransport {

	/// Returns the IPC transport reference if this is an IPC transport.
	pub fn AsIPC(&self) -> Option<&IPCTransport> {
		match self {
			Self::IPC(Transport) => Some(Transport),

			_ => None,
		}
	}
}

use crate::Transport::{
	Channel::IPCTransport::ChannelIPCTransport as IPCTransport,
	Strategy::Transport::StrategyTransport,
};

#[cfg(feature = "grpc")]
use crate::Transport::Channel::gRPCTransport;

#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::ChannelWASMTransport as WASMTransportImpl;

#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;
