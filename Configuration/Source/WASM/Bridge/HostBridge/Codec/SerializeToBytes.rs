//! # WASM::Bridge::HostBridge::Codec::SerializeToBytes: JSON serialization
//!
//! ## Contract
//!
//! - `Fn<T: Serialize>(data) -> Result<Bytes>`: serializes `data` to JSON
//!   bytes.
//!
//! ## Limits
//!
//! - Returns an error when JSON serialization fails.

/// Utility function to serialize data to Bytes
///
/// # Errors
///
/// Returns an error when JSON serialization fails.
pub fn Fn<T:Serialize>(data:&T) -> Result<Bytes> {

	serde_json::to_vec(data)
		.map(Bytes::from)
		.map_err(|e| anyhow::anyhow!("Serialization error: {}", e))
}

use anyhow::Result;

use bytes::Bytes;

use serde::Serialize;
