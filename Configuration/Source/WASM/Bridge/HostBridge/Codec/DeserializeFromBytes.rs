//! # WASM::Bridge::HostBridge::Codec::DeserializeFromBytes: JSON deserialization
//!
//! ## Contract
//!
//! - `Fn<T: DeserializeOwned>(bytes) -> Result<T>`: deserializes JSON bytes
//!   into `T`.
//!
//! ## Limits
//!
//! - Returns an error when the bytes are not valid JSON for `T`.

/// Utility function to deserialize Bytes to data
///
/// # Errors
///
/// Returns an error when the bytes are not valid JSON for `T`.
pub fn Fn<T:DeserializeOwned>(bytes:&Bytes) -> Result<T> {

	serde_json::from_slice(bytes)
		.map_err(|e| anyhow::anyhow!("Deserialization error: {}", e))
}

use anyhow::Result;

use bytes::Bytes;

use serde::de::DeserializeOwned;
