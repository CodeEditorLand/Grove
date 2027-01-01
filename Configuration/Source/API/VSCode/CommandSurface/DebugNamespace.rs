//! # VSCode::CommandSurface::DebugNamespace: the `debug` API surface
//!
//! ## Contract
//!
//! - `Methods::Construction::New::new() -> Self` /
//!   `Methods::Construction::NewWithTransport::NewWithTransport(<Transport>) ->
//!   Self`: build the namespace with an empty registration store and an
//!   optional transport.
//! - `Methods::Registration::RegisterDebugConfigurationProvider(<Type>) ->
//!   Disposable`: stores a registration under `"debug"` with `<Type>` as
//!   selector, forwards a `debug.registerDebugConfigurationProvider`
//!   notification (`{extension_id, handle, type}`) when a transport is wired,
//!   and returns a `Disposable` that removes it and forwards
//!   `debug.unregisterDebugConfigurationProvider` (`{extension_id, handle}`).
//! - `Methods::Sessions::StartDebugging(<Config>) -> Result<(), String>`:
//!   forwards `debug.startDebugging` (`{config}`) through the transport;
//!   refuses with `Err` when no transport is wired (mechanism: `Result`).
//! - `Methods::Sessions::StopDebugging() -> Result<(), String>`: forwards
//!   `debug.stopDebugging`; refuses with `Err` when no transport is wired.
//! - `Methods::Registration::{RegisterDebugAdapterDescriptorFactory,
//!   RegisterDebugAdapterTrackerFactory}(<Type>) -> Disposable`: register the
//!   adapter factories and forward their lifecycle notifications.
//! - `Methods::Sessions::{ActiveDebugSession, ActiveDebugConsole,
//!   ActiveStackItem, AsDebugSourceURI}` and
//!   `Methods::Breakpoints::Breakpoints`: round-trip the matching `debug:*`
//!   request and refuse when no transport is wired.
//! - `Methods::Breakpoints::{AddBreakpoints(<Breakpoints>),
//!   RemoveBreakpoints(<Breakpoints>)}`: update the local breakpoint registry
//!   and, when a transport is wired, forward `debug:addBreakpoints` /
//!   `debug:removeBreakpoints`. Breakpoints are keyed by `id` when present,
//!   otherwise by their JSON value.
//! - `Methods::Breakpoints::Breakpoints()` reads `debug:breakpoints` when the
//!   host answers, and falls back to the local breakpoint registry when no
//!   transport is wired or the host request fails.
//! - `Methods::Events::{OnDidStartDebugSession, OnDidTerminateDebugSession,
//!   OnDidChangeActiveDebugSession, OnDidChangeBreakpoints,
//!   OnDidReceiveDebugSessionCustomEvent, OnDidChangeActiveStackItem}`:
//!   register event subscriptions and forward their lifecycle notifications.
//! - `Methods::State::ActiveRegistrationCount() -> usize`: number of stored
//!   registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the provider object to Mountain, only the debug type string.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track debug sessions; it only forwards requests.
//! - Breakpoint state is in-memory only and is not persisted across host
//!   restarts; local additions are not reconciled with a host reply beyond
//!   replacing the returned list.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Methods`: `Breakpoints`, `Construction`, `Events`, `Registration`,
//!   `Sessions`, `State`, `Transport`.
//! - `Clone`/`Default`: the trait impls.
//! - `Test`: the debug tests.

pub mod Clone;

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Debug namespace - the `vscode.debug` surface.
#[derive(Debug)]
pub struct CommandSurfaceDebugNamespace {

	/// Active debug configuration provider registrations.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) store:
		Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) transport:
		Option<Arc<Transport>>,

	/// Locally tracked breakpoints (the fallback for `Breakpoints()` and the
	/// immediate state for add/remove before the host echoes).
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) breakpoints:
		Arc<RwLock<Vec<serde_json::Value>>>,
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
