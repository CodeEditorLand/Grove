//! # VSCode::WindowSurface::OutputChannel: one named log sink
//!
//! ## Contract
//!
//! - `Struct::new(<Name>) -> Self` / `NewWithTransport(<Name>, <Transport>) ->
//!   Self`: build a named channel, optionally wired to a transport.
//! - `Struct::AppendLine(<Line>)` and `Struct::append(<Value>)`: write the
//!   prefixed line to the local dev log (`output` tag) and forward
//!   `output:append` with the channel name and line over the transport when one
//!   is wired.
//! - `Struct::show()`, `hide()`, `clear()` and `dispose()`: send `output:show`,
//!   `output:hide`, `output:clear` and `output:dispose` with the channel name
//!   over the transport when one is wired; otherwise they are no-ops.
//! - `MUST NOT` block on the transport: each notification is spawned as a
//!   background task.
//!
//! ## Limits
//!
//! - Does not track channel state or delivery; serialization failures are
//!   discarded.

pub mod Construction;

pub mod Control;

pub mod Output;

/// A named output channel that logs locally and forwards append/show/hide/
/// dispose to Mountain.
#[derive(Debug, Clone)]
pub struct WindowSurfaceOutputChannel {
	/// The name of the output channel
	pub(super) name: String,

	/// Transport for forwarding notifications to Mountain
	pub(super) transport: Option<Arc<Transport>>,
}

use std::sync::Arc;

use crate::Transport::Strategy::Transport::StrategyTransport as Transport;
