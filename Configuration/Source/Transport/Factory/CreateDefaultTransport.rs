//! # Transport::Factory::CreateDefaultTransport: the default transport
//!
//! ## Contract
//!
//! - `Fn() -> Strategy::Transport`: returns the default gRPC transport.
//!
//! ## Limits
//!
//! - Does not connect the transport.

use crate::Transport::Strategy::Transport::Enum as Transport;

/// Creates the default transport (gRPC to localhost).
pub fn Fn() -> Transport { Transport::default() }
