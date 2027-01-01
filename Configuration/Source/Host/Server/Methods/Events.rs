//! # Host::Server::Methods::Events: broadcast host events to gRPC subscribers
//!
//! ## Contract
//!
//! - `Struct::Publish(<EventType>, <identifier>, <correlation id>, <data>)`:
//!   serializes `data` as JSON into `ExtensionEvent.event_data` and sends it on
//!   the broadcast channel; skipped when no subscriber exists.
//! - `GroveEventStream::subscribe_events`: returns an `EventStream` that yields
//!   broadcast events passing `SubscribeRequest`'s extension-id and event-type
//!   filters; lagged receivers skip missed events.
//!
//! ## Limits
//!
//! - Only events produced by adapter RPCs (`ACTIVATED`, `DEACTIVATED`, `ERROR`,
//!   `API_CALL`, `CONFIGURATION_CHANGED`) are broadcast; the host's own
//!   `EmitEvent` path is not tapped.
//! - The channel capacity is 256 events; slower subscribers lag and skip.

impl HostServer {
	/// Broadcast one extension event to the subscribers of `GroveEventStream`.
	pub(in crate::Host::Server) fn Publish(
		&self,

		kind: extension_event::EventType,

		identifier: Option<&ExtensionIdentifier>,

		correlation_id: &str,

		data: serde_json::Value,
	) {
		if self.events.receiver_count() == 0 {
			return;
		}

		let _ = self.events.send(ExtensionEvent {
			correlation_id: correlation_id.to_string(),

			event_data: serde_json::to_vec(&data).unwrap_or_default(),

			extension_id: identifier.cloned(),

			kind: kind as i32,

			timestamp_ms: Hosted::Time::Now_Millis::Fn() as i64,

			..Default::default()
		});
	}
}

/// Stream of broadcast extension events filtered for one subscription.
pub struct EventStream {
	/// Broadcast receiver created for the subscription.
	pub(in crate::Host::Server) receiver:
		tokio::sync::broadcast::Receiver<ExtensionEvent>,

	/// Extension-id and event-type filter of the subscription.
	pub(in crate::Host::Server) filter: SubscribeRequest,
}

impl tonic::codegen::tokio_stream::Stream for EventStream {
	type Item = Result<ExtensionEvent, tonic::Status>;

	fn poll_next(
		self: std::pin::Pin<&mut Self>,

		cx: &mut std::task::Context<'_>,
	) -> std::task::Poll<Option<Self::Item>> {
		let this = self.get_mut();

		loop {
			let mut Receive = std::pin::pin!(this.receiver.recv());

			match Receive.as_mut().poll(cx) {
				std::task::Poll::Ready(Ok(event)) => {
					if MatchesFilter(&this.filter, &event) {
						return std::task::Poll::Ready(Some(Ok(event)));
					}
				},

				std::task::Poll::Ready(Err(
					tokio::sync::broadcast::error::RecvError::Lagged(_),
				)) => {},

				std::task::Poll::Ready(Err(
					tokio::sync::broadcast::error::RecvError::Closed,
				)) => {
					return std::task::Poll::Ready(None);
				},

				std::task::Poll::Pending => {
					return std::task::Poll::Pending;
				},
			}
		}
	}
}

#[tonic::async_trait]
impl GroveEventStream for HostService {
	type SubscribeEventsStream = EventStream;

	async fn subscribe_events(
		&self,

		request: tonic::Request<SubscribeRequest>,
	) -> std::result::Result<
		tonic::Response<Self::SubscribeEventsStream>,
		tonic::Status,
	> {
		Ok(tonic::Response::new(EventStream {
			filter: request.into_inner(),
			receiver: self.server.events.subscribe(),
		}))
	}
}

use std::future::Future;

use crate::{
	Host::Server::{HostServer, HostService, Methods::Mapping::MatchesFilter},
	Transport::Channel::gRPCTransport::Generated::{
		ExtensionEvent,
		ExtensionIdentifier,
		SubscribeRequest,
		extension_event,
		grove_event_stream_server::GroveEventStream,
	},
};
