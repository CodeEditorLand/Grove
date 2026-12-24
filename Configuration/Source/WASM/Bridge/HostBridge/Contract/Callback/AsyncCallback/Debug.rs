//! # WASM::Bridge::HostBridge::Contract::Callback::AsyncCallback::Debug: debug formatting
//!
//! ## Contract
//!
//! - `Debug` prints `AsyncCallback { message_id }`.
//!
//! ## Limits
//!
//! - Does not print the sender.

use super::Struct;

impl std::fmt::Debug for Struct {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.debug_struct("AsyncCallback")
			.field("message_id", &self.message_id)
			.finish()
	}
}
