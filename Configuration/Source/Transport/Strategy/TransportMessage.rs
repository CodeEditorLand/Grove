//! # Transport::Strategy::TransportMessage: transport message wrapper
//!
//! ## Contract
//!
//! - `StrategyTransportMessage`: message type identifier, message ID,
//!   timestamp, payload and optional metadata.
//! - `new` assigns a UUID and Unix timestamp, `WithMetadata` sets metadata,
//!   `ToBytes` and `FromBytes` serialize through JSON.
//!
//! ## Limits
//!
//! - JSON codec only; no framing.

pub mod FromBytes;

pub mod New;

pub mod ToBytes;

pub mod WithMetadata;

/// Transport message wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyTransportMessage {
	/// Message type identifier
	pub message_type: String,

	/// Message ID for correlation
	pub message_id: String,

	/// Timestamp (Unix epoch)
	pub timestamp: u64,

	/// Message payload
	pub payload: Bytes,

	/// Optional metadata
	pub metadata: Option<serde_json::Value>,
}

use bytes::Bytes;
use serde::{Deserialize, Serialize};
