//! # WASM::Bridge::HostBridge::Contract::Callback::AsyncHostFunctionCallback: async callback type
//!
//! ## Contract
//!
//! - `CallbackAsyncHostFunctionCallback`: `fn(Vec<Bytes>) -> Box<dyn Future<Output = Result<Bytes>> + Send +
//!   Unpin>`.
//!
//! ## Limits
//!
//! - Function pointer only; no captured state.

/// Async host function callback type
pub type CallbackAsyncHostFunctionCallback = fn(
	Vec<Bytes>,
) -> Box<
	dyn std::future::Future<Output = Result<Bytes>> + Send + Unpin,

>;

use anyhow::Result;

use bytes::Bytes;
