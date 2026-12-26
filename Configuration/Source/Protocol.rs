//! # Protocol: communication with Mountain and other services
//!
//! ## Contract
//!
//! - Declares the children `Constants`, `MessageType`, `ProtocolConfig`,
//!   `ProtocolError`, `SpineConnection` and the test module.
//! - `Constants`: the protocol default constants (`SpineProtocolVersion`,
//!   `DefaultMountainEndpoint`, `DefaultConnectionTimeoutMilliseconds`,
//!   `DefaultHeartbeatIntervalSeconds`, `DefaultMessageBufferSize`).
//! - `ProtocolConfig::Struct`: `Default` uses version `1.0.0`, endpoint
//!   `ws://127.0.0.1:5051`, 5000 ms timeout, 30 s heartbeat and 8192-byte
//!   buffer; TLS and compression disabled.
//! - `MessageType::Enum`: `AsU32` and `FromU32` map the seven variants to
//!   `0..=6`; `FromU32` returns `None` outside that range.
//! - Refuses an unknown numeric message type (mechanism: `Option`).
//!
//! ## Limits
//!
//! - `SpineConnection::SpineConnectionImpl::Methods::Lifecycle::Connect` sets
//!   the state to `Connected` and stamps the heartbeat without opening a
//!   channel; `Methods::SendRequest` only checks that state and returns an
//!   empty payload.
//! - The EchoAction methods are compiled only with the `grove_echo` feature.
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
