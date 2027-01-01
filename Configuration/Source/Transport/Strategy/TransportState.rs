//! # Transport::Strategy::TransportState: transport lifecycle state
//!
//! ## Contract
//!
//! - `StrategyTransportState`: the lifecycle states `Disconnected`, `Connecting`, `Connected`,
//!   `SendPending`, `Reply`, `Error` and `Closed`.
//! - `Encode`/`Decode`: encode to and decode from the byte stored in an atomic;
//!   `IsUsable` accepts `Connected`, `Reply` and `Error`.
//! - `Display` prints their lower-case names.
//!
//! ## Limits
//!
//! - An unknown state byte decodes as `Disconnected`.

pub mod Decode;

pub mod Display;

pub mod Encode;

pub mod IsUsable;

/// Lifecycle state of a transport.
///
/// The state machine is `Disconnected -> Connecting -> Connected ->
/// SendPending -> Reply/Error -> Closed`. `Reply` and `Error` are post-send
/// states; a transport whose connection is still usable may start another send
/// from either one. `Closed` is reached by `close`; `connect` may start again
/// from any non-connecting state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum StrategyTransportState {

	/// No connection is open.
	Disconnected,

	/// A connection attempt is in progress.
	Connecting,

	/// A connection is open and ready for a send.
	Connected,

	/// A send is in progress and waiting for its reply.
	SendPending,

	/// The last send returned a reply.
	Reply,

	/// The last send failed, or a connection attempt failed.
	Error,

	/// The transport was closed.
	Closed,
}
