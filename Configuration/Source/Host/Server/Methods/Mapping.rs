//! # Host::Server::Methods::Mapping: pure wire conversions of the host adapter
//!
//! ## Contract
//!
//! - `IdentifierOf(<id>, <version>) -> ExtensionIdentifier`.
//! - `StateOf(<ExtensionState>) -> extension_status::State`: `Loaded`,
//!   `Activated`, `Deactivated` and `Error` map one-to-one to the wire enum.
//! - `StatusOf`, `MetadataOf`, `ManifestOf`: project a manager `ExtensionInfo`
//!   record onto the wire messages; `transport` is `"wasm"` because Grove only
//!   activates WASM guests.
//! - `ArgumentsOf(<bytes>)`: a JSON array decodes to its items, any other JSON
//!   value becomes one argument, non-JSON bytes become one string argument, and
//!   empty bytes decode to no arguments.
//! - `KindName`, `MatchesFilter`, `NowMilliseconds`: event-stream filter and
//!   timestamp helpers.
//!
//! ## Limits
//!
//! - `ExtensionInfo` carries no per-extension error text or activation time, so
//!   `StatusOf` reports an empty `error_message` and `0` `activation_time_ms`.
//! - `ManifestOf` reports the entry point path only; binary data and
//!   configuration are not echoed back.

/// Build an `ExtensionIdentifier` from an id and version.
pub(in crate::Host::Server) fn IdentifierOf(
	id:&str,

	version:&str,
) -> ExtensionIdentifier {
	ExtensionIdentifier { id:id.to_string(), version:version.to_string() }
}

/// Convert a manager extension state to the wire status enum.
pub(in crate::Host::Server) fn StateOf(
	state:ExtensionState,
) -> extension_status::State {
	match state {
		ExtensionState::Loaded => extension_status::State::Loaded,

		ExtensionState::Activated => extension_status::State::Activated,

		ExtensionState::Deactivated => extension_status::State::Deactivated,

		ExtensionState::Error => extension_status::State::Error,
	}
}

/// Build the wire status for a loaded extension record.
pub(in crate::Host::Server) fn StatusOf(
	info:&ExtensionInfo,
) -> ExtensionStatus {
	ExtensionStatus {
		activation_time_ms:0,

		current_state:StateOf(info.state) as i32,

		error_message:String::new(),

		transport:"wasm".to_string(),

		..Default::default()
	}
}

/// Build the wire metadata for a loaded extension record.
pub(in crate::Host::Server) fn MetadataOf(
	info:&ExtensionInfo,
) -> ExtensionMetadata {
	ExtensionMetadata {
		activation_events:info.activation_events.clone(),

		capabilities:info
			.capabilities
			.iter()
			.map(|capability| (capability.clone(), "true".to_string()))
			.collect(),

		description:info.description.clone(),

		display_name:info.display_name.clone(),

		identifier:Some(IdentifierOf(&info.id, &info.version)),

		..Default::default()
	}
}

/// Build the wire manifest for a loaded extension record.
pub(in crate::Host::Server) fn ManifestOf(
	info:&ExtensionInfo,
) -> ExtensionManifest {
	ExtensionManifest {
		entry_point:info.entry_point.display().to_string(),

		metadata:Some(MetadataOf(info)),

		..Default::default()
	}
}

/// Decode the `arguments` bytes of an `ExtensionAPICall` into the JSON
/// argument list the API bridge expects.
pub(in crate::Host::Server) fn ArgumentsOf(
	bytes:&[u8],
) -> Vec<serde_json::Value> {
	if bytes.is_empty() {
		return Vec::new();
	}

	match serde_json::from_slice::<serde_json::Value>(bytes) {
		Ok(serde_json::Value::Array(items)) => items,

		Ok(other) => vec![other],

		Err(_) => {
			vec![serde_json::Value::String(
				String::from_utf8_lossy(bytes).into_owned(),
			)]
		},
	}
}

/// Proto event-kind name used by `SubscribeRequest.EventTypes` filters.
pub(in crate::Host::Server) fn KindName(kind:i32) -> &'static str {
	match kind {
		value if value == extension_event::EventType::Activated as i32 => {
			"ACTIVATED"
		},

		value if value == extension_event::EventType::Deactivated as i32 => {
			"DEACTIVATED"
		},

		value if value == extension_event::EventType::Error as i32 => "ERROR",

		value if value == extension_event::EventType::ApiCall as i32 => {
			"API_CALL"
		},

		value
			if value
				== extension_event::EventType::ConfigurationChanged as i32 =>
		{
			"CONFIGURATION_CHANGED"
		},

		_ => "UNKNOWN",
	}
}

/// Whether `event` passes the subscription filter.
pub(in crate::Host::Server) fn MatchesFilter(
	filter:&SubscribeRequest,

	event:&ExtensionEvent,
) -> bool {
	if !filter.extensions.is_empty() {
		let Wanted = event
			.extension_id
			.as_ref()
			.map(|identifier| {
				filter
					.extensions
					.iter()
					.any(|candidate| candidate.id == identifier.id)
			})
			.unwrap_or(false);

		if !Wanted {
			return false;
		}
	}

	if !filter.event_types.is_empty() {
		let name = KindName(event.kind);

		if !filter
			.event_types
			.iter()
			.any(|wanted| wanted.eq_ignore_ascii_case(name))
		{
			return false;
		}
	}

	true
}

/// Current UNIX time in milliseconds.
pub(in crate::Host::Server) fn NowMilliseconds() -> i64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|elapsed| elapsed.as_millis() as i64)
		.unwrap_or(0)
}

use crate::{
	Host::Extension::ExtensionManager::Contract::{
		ExtensionInfo::Struct as ExtensionInfo,
		ExtensionState::Enum as ExtensionState,
	},
	Transport::Channel::gRPCTransport::Generated::{
		ExtensionEvent,
		ExtensionIdentifier,
		ExtensionManifest,
		ExtensionMetadata,
		ExtensionStatus,
		SubscribeRequest,
		extension_event,
		extension_status,
	},
};
