//! # Transport::Channel::IPCTransport::Methods::Framing: frame encoding and I/O
//!
//! ## Contract
//!
//! - Declares `BuildEnvelope`, `ReadFrame`, `SendFrame` and `WriteFrame`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod BuildEnvelope;

pub mod ReadFrame;

pub mod SendFrame;

pub mod WriteFrame;
