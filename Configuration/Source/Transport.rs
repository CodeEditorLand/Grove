//! # Transport: communication strategies for Grove
//!
//! ## Contract
//!
//! - Declares `GRPCTransport`, `IPCTransport`, `Strategy`, `WASMTransport` and
//!   (under the `websocket` feature) `MistTransport`.
//! - `DefaultConnectionTimeoutMilliseconds: u64 = 5000` and
//!   `DefaultRequestTimeoutMilliseconds: u64 = 30000`: the default connect and
//!   request timeouts.
//! - `TransportConfig`: timeout, retry and keepalive settings; `Default`
//!   installs the two timeout constants, 3 retries, a 1 s retry delay and a 30
//!   s keepalive, and each `With*` method sets one field and returns `self`.
//! - `CreateDefaultTransport() -> Strategy::Transport`: the default gRPC
//!   transport.
//! - `CreateGRPCTransport(Address: &str) -> Result<Strategy::Transport>`:
//!   builds a gRPC transport for `Address`.
//! - `CreateIPCTransport() -> Result<Strategy::Transport>`: builds an IPC
//!   transport at the platform default socket or pipe.
//! - `CreateWebSocketTransport(Address: &str) -> Result<Strategy::Transport>`
//!   (feature `websocket`): builds an unconnected Mist transport.
//! - `CreateWASMTransport(EnableWASI: bool, MemoryLimitMegabytes: u64,
//!   MaxExecutionTimeMilliseconds: u64) -> Result<Strategy::Transport>`: async;
//!   builds a WASM transport on the ambient reactor.
//! - Refuses a transport construction the child constructor rejects (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not connect any transport it creates; the Mist transport must be
//!   connected with `.connect().await` before use.
//! - Without the `websocket` feature, `MistTransport` and
//!   `CreateWebSocketTransport` do not exist.

#[cfg(feature = "grpc")]
pub mod GRPCTransport;

pub mod IPCTransport;

pub mod Strategy;

#[cfg(feature = "wasm")]
pub mod WASMTransport;

#[cfg(feature = "websocket")]
pub mod MistTransport;

use std::time::Duration;

use anyhow::Result;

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

			KeepaliveEnabled:true,

			KeepaliveInterval:Duration::from_secs(30),

			MaximumRetries:3,

			RequestTimeout:Duration::from_millis(
				DefaultRequestTimeoutMilliseconds,
			),

			RetryDelay:Duration::from_millis(1000),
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
///
/// # Errors
///
/// Propagates any error from `GRPCTransport::Struct::New`; that constructor
/// currently never fails.
pub fn CreateGRPCTransport(Address:&str) -> Result<Strategy::Transport> {
	#[cfg(feature = "grpc")]
	{
		return Ok(Strategy::Transport::gRPC(GRPCTransport::Struct::New(
			Address,
		)?));
	}

	#[cfg(not(feature = "grpc"))]
	{
		let _ = Address;

		Err(anyhow::anyhow!("gRPC feature disabled"))
	}
}

/// Creates an IPC transport using the default socket/pipe path.
///
/// # Errors
///
/// Propagates any error from `IPCTransport::IPCTransport::New`, which fails on
/// platforms that are neither Unix nor Windows.
pub fn CreateIPCTransport() -> Result<Strategy::Transport> {
	Ok(Strategy::Transport::IPC(IPCTransport::IPCTransport::New()?))
}

/// Creates a WebSocket transport connecting to the Mist server at `address`.
///
/// Requires the `websocket` cargo feature. The returned transport must be
/// connected with `.connect().await` before use.
#[cfg(feature = "websocket")]
pub fn CreateWebSocketTransport(Address:&str) -> Result<Strategy::Transport> {
	Ok(Strategy::Transport::WebSocket(
		MistTransport::websocket::MistTransport::New(Address),
	))
}

/// Creates a WASM transport with the given configuration.
///
/// Async because the WASM runtime is built on the ambient reactor, so the
/// epoch ticker outlives the constructor.
///
/// # Errors
///
/// Returns an error when the WASM runtime cannot be created.
#[cfg(feature = "wasm")]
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

	/// Asserts the default config carries the default connection timeout.
	#[test]
	fn TestTransportConfigDefault() {
		let Configuration = TransportConfig::default();

		assert_eq!(
			Configuration.ConnectionTimeout.as_millis(),
			DefaultConnectionTimeoutMilliseconds as u128
		);
	}

	/// Asserts the builder methods set the connection timeout and retry count.
	#[test]
	fn TestTransportConfigBuilder() {
		let Configuration = TransportConfig::default()
			.WithConnectionTimeout(Duration::from_secs(10))
			.WithMaximumRetries(5);

		assert_eq!(Configuration.ConnectionTimeout.as_secs(), 10);

		assert_eq!(Configuration.MaximumRetries, 5);
	}

	/// Asserts the default transport constructs one of the three non-Mist
	/// strategies.
	#[test]
	fn TestTransportDefault() {
		let TransportValue = CreateDefaultTransport();

		match TransportValue {
			#[cfg(feature = "grpc")]
			Strategy::Transport::gRPC(_) => {},

			Strategy::Transport::IPC(_) => {},

			#[cfg(feature = "wasm")]
			Strategy::Transport::WASM(_) => {},
		}
	}
}
