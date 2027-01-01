//! # Transport::Strategy::TransportStrategy: the transport contract
//!
//! ## Contract
//!
//! - `StrategyTransportStrategy`: `connect`, `send`, `SendNoResponse`, `close`,
//!   `IsConnected` and `TransportType`, with an associated `Error` type.
//! - `send` and `SendNoResponse` perform real transport I/O; a strategy never
//!   returns an empty success without a reply.
//!
//! ## Limits
//!
//! - Provides no implementation; each channel owns its strategy.

/// Transport strategy trait
///
/// All transport implementations must implement this trait to provide
/// a common interface for connecting, sending, and closing connections.
#[async_trait]
pub trait StrategyTransportStrategy: Send + Sync {
	/// Error type for this transport
	type Error: std::error::Error + Send + Sync + 'static;

	/// Connect to the transport endpoint
	async fn connect(&self) -> Result<(), Self::Error>;

	/// Send a request and receive a response
	async fn send(&self, request: &[u8]) -> Result<Vec<u8>, Self::Error>;

	/// Send data without expecting a response (fire and forget)
	async fn SendNoResponse(&self, data: &[u8]) -> Result<(), Self::Error>;

	/// Close the transport connection
	async fn close(&self) -> Result<(), Self::Error>;

	/// Check if the transport is connected
	fn IsConnected(&self) -> bool;

	/// Get the transport type identifier
	fn TransportType(&self) -> TransportType;
}

use async_trait::async_trait;

use super::TransportType::StrategyTransportType as TransportType;
