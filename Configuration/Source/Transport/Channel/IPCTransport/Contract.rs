//! # Transport::Channel::IPCTransport::Contract: connection, frame and error types
//!
//! ## Contract
//!
//! - Declares `IPCConnection`, `IPCTransportError` and `MaximumFrameBytes`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod IPCConnection;

pub mod IPCTransportError;

pub mod MaximumFrameBytes;
