//! # Transport::Strategy::Transport::Lifecycle::Connect: connect delegation
//!
//! ## Contract
//!
//! - `Enum::connect(&self) -> anyhow::Result<()>`: delegates to the wrapped
//!   transport with its error context.
//!
//! ## Limits
//!
//! - Every delegated call returns `anyhow::Result` (mechanism: `Try_Anyhow`).

impl Enum {
	/// Connect to the transport
	pub async fn connect(&self) -> anyhow::Result<()> {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(transport) => {
				G!(transport.connect().await |> Try_Anyhow("gRPC connect error: {}"))
			},

			Self::IPC(transport) => {
				G!(transport.connect().await |> Try_Anyhow("IPC connect error: {}"))
			},

			#[cfg(feature = "wasm")]
			Self::WASM(transport) => {
				G!(transport.connect().await |> Try_Anyhow("WASM connect error: {}"))
			},

			#[cfg(feature = "websocket")]
			Self::WebSocket(transport) => {
				G!(transport.connect().await |> Try_Anyhow("WebSocket connect error: {}"))
			},
		}
	}
}

use crate::Transport::Strategy::Transport::Enum;
use crate::Transport::Strategy::TransportStrategy::Trait as TransportStrategy;

use crate::Transport::Channel::IPCTransport::Struct as IPCTransport;
#[cfg(feature = "grpc")]
use crate::Transport::Channel::GRPCTransport;
#[cfg(feature = "wasm")]
use crate::Transport::Channel::WASMTransport::Struct as WASMTransportImpl;
#[cfg(feature = "websocket")]
use crate::Transport::Channel::MistTransport::websocket::MistTransport;
