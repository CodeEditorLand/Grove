//! # Host::Runtime::Lifecycle::Event::LifecycleEvent: lifecycle event types
//!
//! ## Contract
//!
//! - Variants `Initialize`, `Start`, `Stop`, `Dispose`, `Reload`, `Suspend`,
//!   `Resume` and `Custom(String)`.
//! - `MUST` serialize and deserialize as the variant names.
//!
//! ## Limits
//!
//! - The enum carries no transition logic; `LifecycleManager` decides which
//!   events are legal from each state.

/// Lifecycle event types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventLifecycleEvent {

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

use serde::{Deserialize, Serialize};
