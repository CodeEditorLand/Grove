//! # Host::Server::Test: unit tests for the adapter's pure conversions
//!
//! ## Contract
//!
//! - `test_arguments_of_decodes_json_arrays_objects_and_raw_bytes`.
//! - `test_kind_name_maps_every_event_type`.
//! - `test_matches_filter_by_extension_and_event_type`.
//! - `test_state_of_maps_every_extension_state`.
//!
//! ## Limits
//!
//! - Pure conversions only; no host, runtime or socket is created.

#[cfg(test)]
mod Test {
	#[test]
	fn test_arguments_of_decodes_json_arrays_objects_and_raw_bytes() {
		assert!(ArgumentsOf(&[]).is_empty());

		let items = ArgumentsOf(b"[1,\"two\",{\"three\":3}]");

		assert_eq!(items.len(), 3);

		assert_eq!(items[0], serde_json::json!(1));

		let single = ArgumentsOf(b"{\"uri\":\"file:///a\"}");

		assert_eq!(single.len(), 1);

		assert_eq!(single[0], serde_json::json!({ "uri":"file:///a" }));

		let raw = ArgumentsOf(b"not-json");

		assert_eq!(raw.len(), 1);

		assert_eq!(raw[0], serde_json::json!("not-json"));
	}

	#[test]
	fn test_kind_name_maps_every_event_type() {
		assert_eq!(KindName(EventType::Activated as i32), "ACTIVATED");

		assert_eq!(KindName(EventType::Deactivated as i32), "DEACTIVATED");

		assert_eq!(KindName(EventType::Error as i32), "ERROR");

		assert_eq!(KindName(EventType::ApiCall as i32), "API_CALL");

		assert_eq!(
			KindName(EventType::ConfigurationChanged as i32),
			"CONFIGURATION_CHANGED"
		);

		assert_eq!(KindName(-1), "UNKNOWN");
	}

	#[test]
	fn test_matches_filter_by_extension_and_event_type() {
		let event = ExtensionEvent {
			extension_id: Some(IdentifierOf("publisher.one", "1.0.0")),

			kind: EventType::Activated as i32,

			..Default::default()
		};

		assert!(MatchesFilter(&SubscribeRequest::default(), &event));

		let by_id = SubscribeRequest {
			extensions: vec![IdentifierOf("publisher.one", "")],

			..Default::default()
		};

		assert!(MatchesFilter(&by_id, &event));

		let other_id = SubscribeRequest {
			extensions: vec![IdentifierOf("publisher.two", "")],

			..Default::default()
		};

		assert!(!MatchesFilter(&other_id, &event));

		let by_type = SubscribeRequest {
			event_types: vec!["activated".to_string()],

			..Default::default()
		};

		assert!(MatchesFilter(&by_type, &event));

		let other_type = SubscribeRequest {
			event_types: vec!["ERROR".to_string()],

			..Default::default()
		};

		assert!(!MatchesFilter(&other_type, &event));
	}

	#[test]
	fn test_state_of_maps_every_extension_state() {
		assert_eq!(
			StateOf(ExtensionState::Loaded) as i32,
			extension_status::State::Loaded as i32
		);

		assert_eq!(
			StateOf(ExtensionState::Activated) as i32,
			extension_status::State::Activated as i32
		);

		assert_eq!(
			StateOf(ExtensionState::Deactivated) as i32,
			extension_status::State::Deactivated as i32
		);

		assert_eq!(
			StateOf(ExtensionState::Error) as i32,
			extension_status::State::Error as i32
		);
	}

	use crate::{
		Host::{
			Extension::ExtensionManager::Contract::ExtensionState::ContractExtensionState as ExtensionState,
			Server::Methods::Mapping::{
				ArgumentsOf,
				IdentifierOf,
				KindName,
				MatchesFilter,
				StateOf,
			},
		},
		Transport::Channel::gRPCTransport::Generated::{
			ExtensionEvent,
			SubscribeRequest,
			extension_event::EventType,
			extension_status,
		},
	};
}
