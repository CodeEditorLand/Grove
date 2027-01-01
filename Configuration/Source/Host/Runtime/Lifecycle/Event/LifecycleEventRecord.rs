//! # Host::Runtime::Lifecycle::Event::LifecycleEventRecord: record of a lifecycle event
//!
//! ## Contract
//!
//! - Serializable record of one transition: extension id, event, previous and
//!   new state, timestamp, duration in milliseconds, success flag and optional
//!   error.
//! - `MUST` carry both states so a record describes the transition, not just
//!   its endpoint.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; `LifecycleManager` writes
//!   successful records with `success: true` and `error: None`, and failed
//!   callback records with `success: false` and `error: Some(message)`.

/// Record of a lifecycle event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLifecycleEventRecord {
	/// Extension ID
	pub extension_id: String,

	/// Event that occurred
	pub event: LifecycleEvent,

	/// Previous state
	pub previous_state: LifecycleState,

	/// New state
	pub new_state: LifecycleState,

	/// Timestamp
	pub timestamp: u64,

	/// Duration in milliseconds
	pub duration_ms: u64,

	/// Success flag
	pub success: bool,

	/// Error message (if failed)
	pub error: Option<String>,
}

use serde::{Deserialize, Serialize};

use crate::Host::Runtime::Lifecycle::{
	Event::LifecycleEvent::EventLifecycleEvent as LifecycleEvent,
	State::LifecycleState::StateLifecycleState as LifecycleState,
};
