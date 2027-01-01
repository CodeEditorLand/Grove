//! # VSCode::CommandSurface::DiagnosticCollection: one optionally named set of diagnostics
//!
//! ## Contract
//!
//! - `Struct::new(<Name>) -> Self`: builds a collection with an optional name
//!   and no transport.
//! - `Struct::NewWithTransport(<Name>, <Transport>) -> Self`: builds a
//!   collection whose mutations are forwarded to Mountain via `SendNoResponse`.
//! - `Struct::set(<URI>, <Diagnostics>)`, `SetRaw(<URI>, <Diagnostics>)`,
//!   `delete(<URI>)`, `clear()` and `dispose()`: send `diagnostics:set`,
//!   `diagnostics:delete`, `diagnostics:clear` and `diagnostics:dispose` over
//!   the transport when one is wired; otherwise they are no-ops.
//! - `MUST NOT` block the caller on the transport: each notification is spawned
//!   as a background task.
//!
//! ## Limits
//!
//! - Does not store diagnostics locally or track delivery; serialization
//!   failures are discarded.
//! - Does not require a name; an absent name is sent as `null` in `clear` and
//!   `dispose`.

pub mod Clear;

pub mod Delete;

pub mod Dispose;

pub mod Fire;

pub mod New;

pub mod NewWithTransport;

pub mod Set;

pub mod SetRaw;

/// A set of diagnostics identified by an optional name and optionally wired to
/// a Mountain transport.
#[derive(Debug, Clone)]
pub struct CommandSurfaceDiagnosticCollection {
	/// The optional name of the diagnostic collection.
	pub(super) name: Option<String>,

	/// Optional transport to Mountain for forwarding diagnostic notifications.
	pub(super) transport: Option<Arc<Transport>>,
}

use std::sync::Arc;

use crate::{
	API::Types::Diagnostic::Diagnostic::DiagnosticDiagnostic as Diagnostic,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
