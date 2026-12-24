//! # Transport::Channel::IPCTransport::Methods::Construction: transport constructors
//!
//! ## Contract
//!
//! - Declares `New` and `WithSocketPath`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod New;

pub mod WithSocketPath;
