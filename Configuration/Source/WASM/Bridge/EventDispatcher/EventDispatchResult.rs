//! # WASM::Bridge::EventDispatcher::EventDispatchResult: event delivery outcome
//!
//! ## Contract
//!
//! - `EventDispatcherEventDispatchResult`: extension id, event name, delivered
//!   flag, optional handler, optional guest status, optional error and duration
//!   in milliseconds.
//!
//! ## Limits
//!
//! - Fire-and-forget: the guest status is recorded, not acted on.

/// Outcome of delivering one event to one guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventDispatcherEventDispatchResult {
	/// Extension the event was addressed to.
	pub extension_id: String,

	/// Event name that was delivered.
	pub event: String,

	/// Whether the guest exported and ran the event handler.
	pub delivered: bool,

	/// Export name that handled the event, when one existed.
	pub handler: Option<String>,

	/// Value the guest's `on_event` returned, when it returned `i32`.
	pub status: Option<i32>,

	/// Error message when the handler existed but failed.
	pub error: Option<String>,

	/// Wall-clock time spent inside the guest call.
	pub duration_ms: u64,
}

use serde::{Deserialize, Serialize};
