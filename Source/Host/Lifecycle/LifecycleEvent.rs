//! # crate::Host::Lifecycle::LifecycleEvent: Lifecycle event types
//!
//! ## What this is
//!
//! Lifecycle event types
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};

/// Lifecycle event types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifecycleEvent {
	/// Extension is being initialized
	Initialize,

	/// Extension is being started
	Start,

	/// Extension is being stopped
	Stop,

	/// Extension is being disposed
	Dispose,

	/// Extension is reloading (hot reload)
	Reload,

	/// Extension is being suspended
	Suspend,

	/// Extension is being resumed
	Resume,

	/// Custom lifecycle event
	Custom(String),
}
