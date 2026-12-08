//! # crate::Host::Lifecycle::LifecycleEventRecord: Record of a lifecycle event
//!
//! ## What this is
//!
//! Record of a lifecycle event
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use serde::{Deserialize, Serialize};

use crate::Host::Lifecycle::{
	LifecycleEvent::LifecycleEvent,
	LifecycleState::LifecycleState,
};

/// Record of a lifecycle event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleEventRecord {
	/// Extension ID
	pub extension_id:String,

	/// Event that occurred
	pub event:LifecycleEvent,

	/// Previous state
	pub previous_state:LifecycleState,

	/// New state
	pub new_state:LifecycleState,

	/// Timestamp
	pub timestamp:u64,

	/// Duration in milliseconds
	pub duration_ms:u64,

	/// Success flag
	pub success:bool,

	/// Error message (if failed)
	pub error:Option<String>,
}
