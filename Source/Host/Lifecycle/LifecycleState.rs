//! # crate::Host::Lifecycle::LifecycleState: Lifecycle state for extensions
//!
//! ## What this is
//!
//! Lifecycle state for extensions
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};

/// Lifecycle state for extensions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifecycleState {
	/// Extension has been created but not initialized
	Created,

	/// Extension is being initialized
	Initializing,

	/// Extension is active and running
	Running,

	/// Extension is being suspended
	Suspending,

	/// Extension is suspended
	Suspended,

	/// Extension is being stopped
	Stopping,

	/// Extension has been stopped
	Stopped,

	/// Extension is being disposed
	Disposing,

	/// Extension has been disposed
	Disposed,

	/// Extension is in an error state
	Error,
}
