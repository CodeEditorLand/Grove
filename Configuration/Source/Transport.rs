//! # Transport: communication strategies for Grove
//!
//! ## What this is
//!
//! The module interface for Grove's transport layer: the `Strategy` trait and
//! gRPC, IPC, WASM and (under the `websocket` feature) Mist transport
//! implementations, plus the shared transport helpers below.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; each strategy owns its
//!   connection errors and refusals.

pub mod GRPCTransport;

pub mod IPCTransport;

pub mod Strategy;

pub mod WASMTransport;

#[cfg(feature = "websocket")]
pub mod MistTransport;

use std::time::Duration;

use anyhow::Result;

// Types accessed via full paths: Transport::Strategy::Transport, etc.

/// Default connection timeout
pub const DefaultConnectionTimeoutMilliseconds:u64 = 5000;

/// Default request timeout
pub const DefaultRequestTimeoutMilliseconds:u64 = 30000;

/// Transport configuration.
#[derive(Debug, Clone)]
pub struct TransportConfig {
	/// Connection timeout.
	pub ConnectionTimeout:Duration,

	/// Request timeout.
	pub RequestTimeout:Duration,

	/// Maximum number of retries.
	pub MaximumRetries:u32,

	/// Delay between retries.
	pub RetryDelay:Duration,

	/// Whether keepalive is enabled.
	pub KeepaliveEnabled:bool,

	/// Keepalive interval.
	pub KeepaliveInterval:Duration,
}

impl Default for TransportConfig {
	fn default() -> Self {
		Self {
			ConnectionTimeout:Duration::from_millis(
				DefaultConnectionTimeoutMilliseconds,
			),

			RequestTimeout:Duration::from_millis(
				DefaultRequestTimeoutMilliseconds,
			),

			MaximumRetries:3,

			RetryDelay:Duration::from_millis(1000),

			KeepaliveEnabled:true,

			KeepaliveInterval:Duration::from_secs(30),
		}
	}
}

impl TransportConfig {
	/// Creates a new `TransportConfig` with default values.
	pub fn New() -> Self { Self::default() }

	/// Sets the connection timeout.
	pub fn WithConnectionTimeout(mut self, Timeout:Duration) -> Self {
		self.ConnectionTimeout = Timeout;

		self
	}

	/// Sets the request timeout.
	pub fn WithRequestTimeout(mut self, Timeout:Duration) -> Self {
		self.RequestTimeout = Timeout;

		self
	}

	/// Sets the maximum number of retries.
	pub fn WithMaximumRetries(mut self, MaximumRetries:u32) -> Self {
		self.MaximumRetries = MaximumRetries;

		self
	}

	/// Sets the retry delay.
	pub fn WithRetryDelay(mut self, Delay:Duration) -> Self {
		self.RetryDelay = Delay;

		self
	}

	/// Enables or disables keepalive.
	pub fn WithKeepalive(mut self, Enabled:bool) -> Self {
		self.KeepaliveEnabled = Enabled;

		self
	}
}

/// Creates the default transport (gRPC to localhost).
pub fn CreateDefaultTransport() -> Strategy::Transport {
	Strategy::Transport::default()
}

/// Creates a gRPC transport connecting to the given address.
pub fn CreateGRPCTransport(Address:&str) -> Result<Strategy::Transport> {
	Ok(Strategy::Transport::gRPC(GRPCTransport::Struct::New(Address)?))
}

/// Creates an IPC transport using the default socket/pipe path.
pub fn CreateIPCTransport() -> Result<Strategy::Transport> {
	Ok(Strategy::Transport::IPC(IPCTransport::IPCTransport::New()?))
}

/// Creates a WebSocket transport connecting to the Mist server at `address`.
///
/// Requires the `websocket` cargo feature. The returned transport must be
/// connected with `.connect().await` before use.
#[cfg(feature = "websocket")]
pub fn CreateWebSocketTransport(Address:&str) -> Result<Strategy::Transport> {
	Ok(Strategy::Transport::WebSocket(MistTransport::MistTransport::New(
		Address,
	)))
}

/// Creates a WASM transport with the given configuration.
///
/// Async because the WASM runtime is built on the ambient reactor, so the
/// epoch ticker outlives the constructor.
pub async fn CreateWASMTransport(
	EnableWASI:bool,

	MemoryLimitMegabytes:u64,

	MaxExecutionTimeMilliseconds:u64,
) -> Result<Strategy::Transport> {
	Ok(Strategy::Transport::WASM(
		WASMTransport::WASMTransportImpl::new(
			EnableWASI,
			MemoryLimitMegabytes,
			MaxExecutionTimeMilliseconds,
		)
		.await?,
	))
}

#[cfg(test)]
mod Test {

	use super::*;

	#[test]
	fn TestTransportConfigDefault() {
		let Configuration = TransportConfig::default();

		assert_eq!(
			Configuration.ConnectionTimeout.as_millis(),
			DefaultConnectionTimeoutMilliseconds as u128
		);
	}

	#[test]
	fn TestTransportConfigBuilder() {
		let Configuration = TransportConfig::default()
			.WithConnectionTimeout(Duration::from_secs(10))
			.WithMaximumRetries(5);

		assert_eq!(Configuration.ConnectionTimeout.as_secs(), 10);

		assert_eq!(Configuration.MaximumRetries, 5);
	}

	#[test]
	fn TestTransportDefault() {
		let TransportValue = CreateDefaultTransport();

		match TransportValue {
			Strategy::Transport::gRPC(_)
			| Strategy::Transport::IPC(_)
			| Strategy::Transport::WASM(_) => {},
		}
	}
}
