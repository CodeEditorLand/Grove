//! # Types::Completion::CompletionItem::New: build a completion item
//!
//! ## Contract
//!
//! - `Struct::new(<Label>) -> Self`: builds an item with only the label set and
//!   every optional field `None`.
//!
//! ## Limits
//!
//! - Carries no command, insert text or text-edit payload.

impl CompletionCompletionItem {
	/// Create a new completion item
	pub fn new(label: String) -> Self {
		Self {
			detail: None,

			documentation: None,

			filter_text: None,

			kind: None,

			label,

			preselect: None,

			sort_text: None,
		}
	}
}

use super::CompletionCompletionItem;
