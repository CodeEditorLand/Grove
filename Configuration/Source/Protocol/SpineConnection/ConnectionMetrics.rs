//! # Protocol::SpineConnection::ConnectionMetrics: connection counters
//!
//! ## Contract
//!
//! - `SpineConnectionConnectionMetrics`: total, successful and failed request
//!   counts, uptime seconds and reconnection attempts.
//!
//! ## Limits
//!
//! - Counters only.

/// Connection metrics for monitoring
#[derive(Clone, Debug, Default)]
pub struct SpineConnectionConnectionMetrics {
	/// Total number of requests sent
	pub total_requests: u64,

	/// Number of successful requests
	pub successful_requests: u64,

	/// Number of failed requests
	pub failed_requests: u64,

	/// Connection uptime in seconds
	pub uptime_seconds: u64,

	/// Number of reconnection attempts
	pub reconnections: u64,
}

// Kind subject for one connection-metrics row.
Common::Define_Notice_Kind!(
	ConnectionMetricsKind,
	"GroveConnectionMetrics",
	SpineConnectionConnectionMetrics,
	Columns = [
		"total_requests",
		"successful_requests",
		"failed_requests",
		"uptime_seconds",
		"reconnections"
	]
);

/// Canonical Container row for one connection-metrics snapshot.
pub type ConnectionMetricsRow =
	Common::Notice::Container<ConnectionMetricsKind>;
