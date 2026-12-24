//! # Transport::Channel::GRPCTransport::Methods::State: lifecycle state helpers
//!
//! ## Contract
//!
//! - Declares `EnsureSendable`, `MarkConnectionLost` and `SetState`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod EnsureSendable;

pub mod MarkConnectionLost;

pub mod SetState;
