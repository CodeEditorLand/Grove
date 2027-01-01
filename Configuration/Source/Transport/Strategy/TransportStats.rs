//! # Transport::Strategy::TransportStats: transport statistics
//!
//! ## Contract
//!
//! - `StrategyTransportStats`: sent, received and error counts, byte counters,
//!   running average latency and uptime seconds.
//! - `RecordSent`, `RecordReceived` and `RecordError` update the counters.
//!
//! ## Limits
//!
//! - `RecordSent` updates the average latency with an integer running average;
//!   it does not track a histogram.

pub mod RecordError;

pub mod RecordReceived;

pub mod RecordSent;

/// Transport statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StrategyTransportStats {
	/// Number of messages sent
	pub messages_sent: u64,

	/// Number of messages received
	pub messages_received: u64,

	/// Number of errors encountered
	pub errors: u64,

	/// Total bytes sent
	pub bytes_sent: u64,

	/// Total bytes received
	pub bytes_received: u64,

	/// Average latency in microseconds
	pub avg_latency_us: u64,

	/// Connection uptime in seconds
	pub uptime_seconds: u64,
}

use serde::{Deserialize, Serialize};
