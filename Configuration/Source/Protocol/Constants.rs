//! # Protocol::Constants: protocol default constants
//!
//! ## Contract
//!
//! - `SpineProtocolVersion::Const`: `1.0.0`.
//! - `DefaultMountainEndpoint::Fn`: `ws://` plus the generated
//!   `MountainDebugREPL_DefaultAddress` (`ws://127.0.0.1:5051`).
//! - `DefaultConnectionTimeoutMilliseconds::Const`: 5000 ms.
//! - `DefaultHeartbeatIntervalSeconds::Const`: 30 s.
//! - `DefaultMessageBufferSize::Const`: 8192 bytes.
//!
//! ## Limits
//!
//! - Defaults only; `ProtocolConfig` fields may override them.

pub mod DefaultConnectionTimeoutMilliseconds;

pub mod DefaultHeartbeatIntervalSeconds;

pub mod DefaultMessageBufferSize;

pub mod DefaultMountainEndpoint;

pub mod SpineProtocolVersion;
