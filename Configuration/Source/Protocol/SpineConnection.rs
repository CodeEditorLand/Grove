//! # Protocol::SpineConnection: gRPC connection to Mountain
//!
//! ## Contract
//!
//! - `SpineConnectionImpl::Struct::new(<Config>) -> Self`: starts
//!   `Disconnected` with default heartbeat config and zeroed metrics.
//! - `Connect` and `Disconnect` set the state and log; `SendRequest` returns
//!   `Err` unless the state is `Connected`, otherwise records metrics and
//!   returns an empty `Vec`.
//! - `SendEchoAction` refuses a disconnected state or an unconnected Echo
//!   client (mechanism: `Result`); with `grove_echo`, `ConnectEchoClient`
//!   opens a tonic channel and stores the client.
//! - `MUST` keep `ConnectionMetrics` updated on each successful `SendRequest`.
//!
//! ## Limits
//!
//! - `Connect` performs no network I/O; it only flips the state to
//!   `Connected`.
//! - `SendRequest` does not transmit the payload and returns an empty `Vec`.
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
