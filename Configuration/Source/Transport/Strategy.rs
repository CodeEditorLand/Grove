//! # Transport::Strategy: the transport contract for Grove
//!
//! ## Contract
//!
//! - `TransportStrategy::Trait`: `connect`, `send`, `SendNoResponse`, `close`,
//!   `IsConnected` and `TransportType`, with an associated `Error` type. `send`
//!   and `SendNoResponse` perform real transport I/O; a strategy never returns
//!   an empty success without a reply.
//! - `TransportState::Enum`: the lifecycle states `Disconnected`, `Connecting`,
//!   `Connected`, `SendPending`, `Reply`, `Error` and `Closed`; `Display`
//!   prints their lower-case names and `IsUsable` accepts `Connected`, `Reply`
//!   and `Error` as states from which a send may start.
//! - `TransportType::Enum`: the `gRPC`, `IPC`, `WASM`, `WebSocket` and
//!   `Unknown` variants; `Display` prints `grpc`, `ipc`, `wasm`, `websocket`
//!   or `unknown`; `FromStr` accepts `grpc`, `ipc`, `wasm`, `websocket` and
//!   `ws` and refuses anything else (mechanism: `Result`).
//! - `Transport::Enum`: the enum wrapping the four strategy implementations;
//!   `TransportType`, `connect`, `send`, `SendNoResponse`, `close` and
//!   `IsConnected` delegate to the wrapped transport, and the `As*` accessors
//!   return the matching variant or `None`. `Default` builds a gRPC transport
//!   at `127.0.0.1:50050` (falling back to `0.0.0.0:50050`) when the `grpc`
//!   feature is enabled; without that feature it builds the platform IPC
//!   transport.
//! - `TransportMessage::Struct`: `new` assigns a UUID and Unix timestamp,
//!   `ToBytes` and `FromBytes` serialize through JSON; `TransportStats::Struct`
//!   records sent, received and error counts and the running average latency.
//! - `Request::RequestCorrelationId::Fn(Request)` and
//!   `Request::RequestMethod::Fn(Request)`: read the JSON correlation id and
//!   `method` fields used by the gRPC and IPC transports; the correlation id
//!   falls back to a fresh UUID and the method to `transport:send`.
//! - Refuses an unknown transport name in `TransportType::FromStr` (mechanism:
//!   `Result`), and every delegated call returns `anyhow::Result` with the
//!   variant's error context (mechanism: `Try_Anyhow`).
//!
//! ## Limits
//!
//! - `Transport` does not expose an accessor for the WebSocket variant.
//! - `Transport::Default` panics if both gRPC constructors fail (mechanism:
//!   `expect`), which the current constructor never does.
//! - Without the `grpc` feature, `Transport::Default` panics if the platform
//!   has no IPC transport (mechanism: `expect`).
//! - `TransportStats::RecordSent` updates the average latency with an integer
//!   running average; it does not track a histogram.
//! - Nothing at this level: declaration file; each child owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Request`: `RequestCorrelationId`, `RequestMethod`.
//! - `Transport`: the union enum, its accessors, lifecycle, operations and
//!   trait impls.
//! - `TransportMessage`: the message struct and its constructors/codecs.
//! - `TransportState`: the lifecycle enum and its helpers.
//! - `TransportStats`: the statistics struct and its recorders.
//! - `TransportStrategy`: the transport trait.
//! - `TransportType`: the kind enum and its `Display`/`FromStr` impls.
//! - `Test`: the strategy tests.

pub mod Request;

pub mod Transport;

pub mod TransportMessage;

pub mod TransportState;

pub mod TransportStats;

pub mod TransportStrategy;

pub mod TransportType;

#[cfg(test)]
mod Test;
