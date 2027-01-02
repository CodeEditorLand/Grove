//! # Protocol::Constants: protocol default constants
//!
//! ## Contract
//!
//! - `SpineProtocolVersion::Const`: `1.0.0`.
//! - `DefaultMountainEndpoint::Fn`: `ws://` plus the generated
//!   `MountainDebugREPL_DefaultAddress` (`ws://127.0.0.1:5051`).
//!
//! ## Limits
//!
//! - Defaults only; `ProtocolConfig` uses `SpineProtocolVersion` and
//!   `DefaultMountainEndpoint`; heartbeat defaults live in
//!   `SpineConnection::HeartbeatConfig` and timeout limits in
//!   `Transport::Limit`.

pub mod DefaultMountainEndpoint;

pub mod SpineProtocolVersion;
