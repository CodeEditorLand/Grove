//! # Transport::Channel::WASMTransport::TransportStrategy: strategy implementation
//!
//! ## Contract
//!
//! - Implements `TransportStrategy::Trait` for `Struct`: `connect` sets the
//!   connected flag, `close` clears it, `send` parses
//!   `module_id:function_name:base64_args` and calls `CallWASMFunction`,
//!   `SendNoResponse` delegates to `send`, `IsConnected` reads the relaxed
//!   atomic and `TransportType` returns `WASM`.
//!
//! ## Limits
//!
//! - `send` refuses a disconnected transport (`NotConnected`), invalid UTF-8,
//!   fewer than three fields or invalid base64 (`InvalidRequest`), and a call
//!   failure (`FunctionCallFailed`).

#[async_trait]
impl TransportStrategy for Struct {

	type Error = WASMTransportError;

	async fn connect(&self) -> Result<(), Self::Error> {
		dev_log!("transport", "WASM transport connecting");

		// WASM transport is always "connected" locally
		self.connected.store(true, Ordering::Relaxed);

		dev_log!("transport", "WASM transport connected");

		Ok(())
	}

	async fn send(&self, request:&[u8]) -> Result<Vec<u8>, Self::Error> {
		let start = std::time::Instant::now();

		G!(Guard(self.IsConnected(), WASMTransportError::NotConnected));

		dev_log!(
			"transport",

			"Sending WASM transport request ({} bytes)",

			request.len()
		);

		// Parse request - it should contain module ID and function name
		// For simplicity, we use a minimal format:
		// module_id:function_name:base64_args
		let request_str = std::str::from_utf8(request)
			.map_err(|e| WASMTransportError::InvalidRequest(e.to_string()))?;

		let parts:Vec<&str> = request_str.splitn(3, ':').collect();

		if parts.len() < 3 {
			return Err(WASMTransportError::InvalidRequest(
				"Invalid request format".to_string(),
			));
		}

		let args =
			vec![Bytes::from(STANDARD.decode(parts[2]).map_err(|e| {
				WASMTransportError::InvalidRequest(e.to_string())
			})?)];

		// Call the WASM function
		let response =
			self.CallWASMFunction(parts[0], parts[1], args).await.map_err(
				|e| WASMTransportError::FunctionCallFailed(e.to_string()),
			)?;

		// Convert response to Vec<u8>
		let response_vec = response.to_vec();

		dev_log!(
			"transport",

			"WASM transport request completed in {}µs",

			(start.elapsed().as_micros() as u64)
		);

		// Decode arguments from base64
		use base64::engine::general_purpose::STANDARD;

		Ok(response_vec)
	}

	async fn SendNoResponse(&self, data:&[u8]) -> Result<(), Self::Error> {
		G!(Guard(self.IsConnected(), WASMTransportError::NotConnected));

		dev_log!(
			"transport",

			"Sending WASM transport request without response ({} bytes)",

			data.len()
		);

		// For fire-and-forget calls, we still execute but ignore the response
		self.send(data).await?;

		Ok(())
	}

	async fn close(&self) -> Result<(), Self::Error> {
		dev_log!("transport", "Closing WASM transport");

		self.connected.store(false, Ordering::Relaxed);

		dev_log!("transport", "WASM transport closed");

		Ok(())
	}

	/// Sync by trait contract (`TransportStrategy::IsConnected`), so it must
	/// not touch a `tokio::sync` lock: reading one by blocking panics on a
	/// runtime thread, and both call sites (`send`, `SendNoResponse`) are
	/// async. A relaxed atomic load is correct here - the flag carries no
	/// invariant beyond itself.
	fn IsConnected(&self) -> bool { self.connected.load(Ordering::Relaxed) }

	fn TransportType(&self) -> TransportType { TransportType::WASM }
}

use std::sync::atomic::Ordering;

use async_trait::async_trait;

use base64::Engine;

use bytes::Bytes;

use crate::{
	Transport::{
		Channel::WASMTransport::Contract::WASMTransportError::Enum as WASMTransportError,
		Strategy::{
			TransportStrategy::Trait as TransportStrategy,
			TransportType::Enum as TransportType,
		},
	},
	dev_log,
};

use super::Struct;
