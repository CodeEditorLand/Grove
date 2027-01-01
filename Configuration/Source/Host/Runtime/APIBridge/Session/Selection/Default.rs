//! # Host::Runtime::APIBridge::Session::Selection::Default: Default builds a zeroed selection
//!
//! ## Contract
//!
//! - Default builds a zeroed selection.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for SessionSelection {
	fn default() -> Self {
		Self {
			end_character: 0,

			end_line: 0,

			start_character: 0,

			start_line: 0,
		}
	}
}

use super::SessionSelection;
