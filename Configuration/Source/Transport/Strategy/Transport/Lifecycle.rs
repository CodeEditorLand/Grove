//! # Transport::Strategy::Transport::Lifecycle: connect, close and status
//!
//! ## Contract
//!
//! - Declares `Close`, `Connect` and `IsConnected`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Close;

pub mod Connect;

pub mod IsConnected;
