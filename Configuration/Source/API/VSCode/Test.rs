//! # VSCode::Test: the API surface tests
//!
//! ## Contract
//!
//! - `test_vscode_api_creation`, `test_position_operations`,
//!   `test_output_channel`, `test_disposable`: exercise API construction,
//!   `Position`, `OutputChannel` logging and `Disposable` disposal.
//! - `MUST` compile only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not exercise transport forwarding or Mountain interactions.

#[cfg(test)]
mod Test {
	use crate::API::{
		Types::Position,
		VSCode::{
			Disposable::Disposable,
			OutputChannel::OutputChannel,
			VSCodeAPI::VSCodeAPI,
		},
	};

	/// Constructing the facade succeeds with default namespaces.
	#[test]
	fn test_vscode_api_creation() {
		let _api = VSCodeAPI::new();

		// Arc fields are always initialized, so just verify creation works
	}

	/// `Position::new` stores the given line and character.
	#[test]
	fn test_position_operations() {
		let pos = Position::Position::new(5, 10);

		assert_eq!(pos.line, 5);

		assert_eq!(pos.character, 10);
	}

	/// Appending a line to an output channel does not fail.
	#[test]
	fn test_output_channel() {
		let channel = OutputChannel::new("test".to_string());

		channel.AppendLine("test message");
	}

	/// Disposing a no-op handle succeeds.
	#[test]
	fn test_disposable() {
		let disposable = Disposable::new();

		disposable.dispose();
	}
}
