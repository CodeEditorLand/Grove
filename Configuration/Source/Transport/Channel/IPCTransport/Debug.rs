//! # Transport::Channel::IPCTransport::Debug: debug formatting
//!
//! ## Contract
//!
//! - `Debug` prints socket path, pipe name, connected flag and state.
//!
//! ## Limits
//!
//! - Does not print the open stream.

impl std::fmt::Debug for ChannelIPCTransport {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("IPCTransport")
			.field("SocketPath", &self.SocketPath)
			.field("PipeName", &self.PipeName)
			.field("Connected", &self.IsConnected())
			.field("State", &self.State())
			.finish()
	}
}

use super::ChannelIPCTransport;

use crate::Transport::Strategy::TransportStrategy::StrategyTransportStrategy as TransportStrategy;
