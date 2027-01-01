//! # Transport::Channel::IPCTransport::Contract::MaximumFrameBytes: frame ceiling
//!
//! ## Contract
//!
//! - `Const`: 64 MiB, the largest IPC frame body accepted.
//!
//! ## Limits
//!
//! - Frames larger than this are refused before their body is read.

/// Largest IPC frame body accepted, in bytes (64 MiB).
pub(in crate::Transport::Channel::IPCTransport) const Const: usize =
	64 * 1024 * 1024;
