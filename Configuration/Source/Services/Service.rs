//! # Services::Service: what a service must provide
//!
//! ## Contract
//!
//! - `Trait: Send + Sync` with `name(&self) -> &str`, `start(&self) -> impl
//!   Future<Output = anyhow::Result<()>> + Send`, `stop(&self) -> impl
//!   Future<Output = anyhow::Result<()>> + Send` and `IsRunning(&self) -> impl
//!   Future<Output = bool> + Send`.
//! - `MUST` keep every future-returning operation `Send` so a service can be
//!   held across runtime threads.
//!
//! ## Limits
//!
//! - `name` is synchronous; only `start`, `stop` and `IsRunning` return
//!   futures.
//! - The trait states no ordering between `start`, `stop` and `IsRunning`;
//!   implementations own that.

/// Service lifecycle interface: a name, start, stop and running check.
pub trait ServicesService: Send + Sync {

	/// Get service name
	fn name(&self) -> &str;

	/// Start the service
	fn start(
		&self,
	) -> impl std::future::Future<Output = anyhow::Result<()>> + Send;

	/// Stop the service
	fn stop(
		&self,
	) -> impl std::future::Future<Output = anyhow::Result<()>> + Send;

	/// Check if service is running
	fn IsRunning(&self) -> impl std::future::Future<Output = bool> + Send;
}
