//! # Protocol: communication with Mountain and other services
//!
//! ## Contract
//!
//! - Declares the children `Constants`, `MessageType`, `ProtocolConfig`,
//!   `ProtocolError`, `SpineConnection` and the test module.
//! - `Constants`: the protocol default constants (`SpineProtocolVersion`,
//!   `DefaultMountainEndpoint`, `DefaultConnectionTimeoutMilliseconds`,
//!   `DefaultHeartbeatIntervalSeconds`, `DefaultMessageBufferSize`).
//! - `ProtocolConfig::ProtocolConfiguration`: `Default` uses version `1.0.0`, endpoint
//!   `ws://127.0.0.1:5051`, 5000 ms timeout, 30 s heartbeat and 8192-byte
//!   buffer; TLS and compression disabled.
//! - `MessageType::ProtocolMessageType`: `AsU32` and `FromU32` map the seven variants to
//!   `0..=6`; `FromU32` returns `None` outside that range.
//! - Refuses an unknown numeric message type (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `SpineConnection::SpineConnectionImpl::Methods::Connect` dials the
//!   configured endpoint through the Mist WebSocket transport when the
//!   `websocket` feature is enabled and moves to `Connected` only after the
//!   dial succeeds; without the feature it returns an explicit error instead of
//!   pretending to be connected. `SendRequest` sends over that live transport
//!   and returns its serialized reply; it refuses a disconnected state. No
//!   inbound request listener exists in this crate.
//! - The EchoAction methods are compiled only with the `grove_echo` feature; no
//!   EchoAction client exists (the referenced generated module is not in this
//!   crate).
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Constants`: the protocol default constants.
//! - `MessageType`: the message-kind enum and its numeric conversions.
//! - `ProtocolConfig`: the configuration struct and its builders.
//! - `ProtocolError`: the error enum.
//! - `SpineConnection`: the Spine connection module.
//! - `Test`: the protocol tests.

pub mod Constants;

pub mod MessageType;

pub mod ProtocolConfig;

pub mod ProtocolError;

pub mod SpineConnection;

#[cfg(test)]
mod Test;
