//! # Transport::Strategy::Transport::Lifecycle::Close: close delegation
//!
//! ## Contract
//!
//! - `Enum::close(&self) -> anyhow::Result<()>`: delegates to the wrapped
//!   transport with its error context.
//!
//! ## Limits
//!
//! - Every delegated call returns `anyhow::Result` (mechanism: `Try_Anyhow`).

impl Enum {
	/// Close the transport
	pub async fn close(&self) -> anyhow::Result<()> {
		match self {
			#[cfg(feature = "grpc")]
			Self::gRPC(transport) => {
				G!(transport.close().await |> Try_Anyhow("gRPC close error: {}"))
			},

			Self::IPC(transport) => {
				G!(transport.close().await |> Try_Anyhow("IPC close error: {}"))
			},

			#[cfg(feature = "wasm")]
			Self::WASM(transport) => {
				G!(transport.close().await |> Try_Anyhow("WASM close error: {}"))
			},

			#[cfg(feature = "websocket")]
			Self::WebSocket(transport) => {
				G!(transport.close().await |> Try_Anyhow("WebSocket close error: {}"))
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
