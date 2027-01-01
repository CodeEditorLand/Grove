//! # Transport::Strategy::Test: transport strategy tests
//!
//! ## Contract
//!
//! - Covers `TransportType` display/parsing, `Transport` display,
//!   `TransportMessage` creation/serialization and `TransportStats` counters.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here opens a real transport connection.

#[cfg(test)]
mod Test {
	/// Asserts `Display` renders the `grpc`, `ipc` and `wasm` names.
	#[test]
	fn test_transport_type_to_string() {
		assert_eq!(TransportType::gRPC.to_string(), "grpc");

		assert_eq!(TransportType::IPC.to_string(), "ipc");

		assert_eq!(TransportType::WASM.to_string(), "wasm");
	}

	/// Asserts `FromStr` parses the known names and refuses `unknown`.
	#[test]
	fn test_transport_type_from_str() {
		assert_eq!(
			"grpc".parse::<TransportType>().unwrap(),

			TransportType::gRPC
		);

		assert_eq!("ipc".parse::<TransportType>().unwrap(), TransportType::IPC);

		assert_eq!(
			"wasm".parse::<TransportType>().unwrap(),

			TransportType::WASM
		);

		assert!("unknown".parse::<TransportType>().is_err());
	}

	/// Asserts `Transport`'s `Display` output contains `Transport`.
	#[test]
	fn test_transport_display() {
		// Create a dummy transport to test Display implementation
		let transport = Transport::default();

		assert!(format!("{}", transport).contains("Transport"));
	}

	/// Asserts `new` records the type, payload and a non-empty message ID.
	#[test]
	fn test_transport_message_creation() {
		let message = TransportMessage::new("test_type", Bytes::from("hello"));

		assert_eq!(message.message_type, "test_type");

		assert_eq!(message.payload, Bytes::from("hello"));

		assert!(!message.message_id.is_empty());
	}

	/// Asserts a message round-trips through `ToBytes` and `FromBytes`.
	#[test]
	fn test_transport_message_serialization() {
		let message = TransportMessage::new("test", Bytes::from("data"));

		let bytes = message.ToBytes().unwrap();

		let deserialized = TransportMessage::FromBytes(&bytes).unwrap();

		assert_eq!(deserialized.message_type, message.message_type);

		assert_eq!(deserialized.payload, message.payload);
	}

	/// Asserts sent, received and error counters and the first latency value.
	#[test]
	fn test_transport_stats() {
		let mut stats = TransportStats::default();

		stats.RecordSent(100, 1000);

		stats.RecordReceived(50);

		stats.RecordError();

		assert_eq!(stats.messages_sent, 1);

		assert_eq!(stats.messages_received, 1);

		assert_eq!(stats.errors, 1);

		assert_eq!(stats.bytes_sent, 100);

		assert_eq!(stats.bytes_received, 50);

		assert_eq!(stats.avg_latency_us, 1000);
	}

	use bytes::Bytes;

	use crate::Transport::Strategy::{
		Transport::StrategyTransport as Transport,
		TransportMessage::StrategyTransportMessage as TransportMessage,
		TransportStats::StrategyTransportStats as TransportStats,
		TransportType::StrategyTransportType as TransportType,
	};
}
