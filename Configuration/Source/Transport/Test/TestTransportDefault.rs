//! # Transport::Test::TestTransportDefault: the default transport constructs a non-Mist strategy

/// Asserts the default transport constructs one of the three non-Mist
/// strategies.
#[test]
fn Fn() {

	match Factory::CreateDefaultTransport::Fn() {
		#[cfg(feature = "grpc")]
		Strategy::Transport::Enum::gRPC(_) => {},

		Strategy::Transport::Enum::IPC(_) => {},

		#[cfg(feature = "wasm")]
		Strategy::Transport::Enum::WASM(_) => {},
	}
}

use super::super::*;
