//! # Services::Service: what a service must provide
//!
//! ## What this is
//!
//! The trait every Grove service implements: a name, and the start, stop and
//! running-state operations, each returning a future so the caller decides
//! whether to await it.
//!
//! ## What it refuses
//!
//! - A blocking service: every operation returns a `Future`, so a service
//!   cannot hide synchronous work behind a method the caller expects to await.
//! - A non-shareable service: the `Send + Sync` bound is the contract, so a
//!   service can be held across the runtime's threads.

/// Service trait
pub trait Service: Send + Sync {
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
	fn is_running(&self) -> impl std::future::Future<Output = bool> + Send;
}
