//! # Transport::Channel::IPCTransport::Methods::State: lifecycle and statistics
//!
//! ## Contract
//!
//! - Declares `DefaultSocketPath`, `EnsureSendable`, `GetSocketPath`,
//!   `GetStatistics`, `MarkConnectionLost`, `SetState` and `State`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod DefaultSocketPath;

pub mod EnsureSendable;

pub mod GetSocketPath;

pub mod GetStatistics;

pub mod MarkConnectionLost;

pub mod SetState;

pub mod State;
