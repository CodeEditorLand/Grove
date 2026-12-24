//! # Transport::Channel::GRPCTransport::Methods::Protocol: endpoint and RPC helpers
//!
//! ## Contract
//!
//! - Declares `BuildEndpoint` and `SendRequest`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod BuildEndpoint;

pub mod SendRequest;
