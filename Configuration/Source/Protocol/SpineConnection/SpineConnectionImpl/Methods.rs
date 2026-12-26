//! # Protocol::SpineConnection::SpineConnectionImpl::Methods: connection methods
//!
//! ## Contract
//!
//! - Declares `Connect`, `Disconnect`, `GetMetrics`, `GetState`, `New`,
//!   `NormalizeEndpoint`, `SendRequest` and `SetHeartbeatConfig`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Connect;

pub mod Disconnect;

pub mod GetMetrics;

pub mod GetState;

pub mod New;

pub mod NormalizeEndpoint;

pub mod SendRequest;

pub mod SetHeartbeatConfig;
