//! # Transport::Channel::GRPCTransport::Methods::Accessors: transport accessors
//!
//! ## Contract
//!
//! - Declares `Address`, `GetChannel`, `Statistics` and `State`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Address;

pub mod GetChannel;

pub mod Statistics;

pub mod State;
