//! # Protocol::SpineConnection: Spine connection to Mountain's Mist WebSocket
//!
//! ## Contract
//!
//! - `SpineConnectionImpl::SpineConnectionSpineConnectionImpl::new(<Config>) ->
//!   Self`: starts `Disconnected` with default heartbeat config and zeroed
//!   metrics.
//! - `Connect` dials the configured Mountain endpoint through the Mist
//!   WebSocket transport (when the `websocket` feature is enabled) and moves to
//!   `Connected`; `Disconnect` closes that transport and moves to
//!   `Disconnected`; `SendRequest` returns `Err` unless the state is
//!   `Connected`, otherwise sends the request, records metrics and returns the
//!   serialized reply.
//! - `SendEchoAction` refuses a disconnected state or an unconnected Echo
//!   client (mechanism: `Result`); with `grove_echo`, `ConnectEchoClient` opens
//!   a tonic channel and stores the client.
//! - `MUST` keep `ConnectionMetrics` updated on each successful `SendRequest`.
//!
//! ## Limits
//!
//! - The transport is Mountain's Mist WebSocket JSON-RPC server
//!   (`ws://127.0.0.1:5051` when `TierWebSocket=Mist`). Without the `websocket`
//!   feature `Connect` and `SendRequest` return an explicit error instead of
//!   pretending to be connected.
//! - No EchoAction client exists: the `grove_echo` block referenced a
//!   `crate::vine::generated::vine` module that is not in this crate and was
//!   removed (a gate naming an undeclared feature never compiled).
//! - Nothing at this level: declaration file; each child owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `ConnectionMetrics`: request and uptime counters.
//! - `ConnectionState`: the connection lifecycle enum.
//! - `HeartbeatConfig`: heartbeat settings and `Default`.
//! - `SpineConnectionImpl`: the connection struct and its methods.
//! - `Test`: the connection tests.

pub mod ConnectionMetrics;

pub mod ConnectionState;

pub mod HeartbeatConfig;

pub mod SpineConnectionImpl;

#[cfg(test)]
mod Test;
