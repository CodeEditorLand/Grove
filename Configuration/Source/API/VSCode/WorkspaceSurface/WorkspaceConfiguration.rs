//! # VSCode::WorkspaceSurface::WorkspaceConfiguration: one settings section
//!
//! ## Contract
//!
//! - `Methods::Construction::{New, NewWithTransport}`: build a configuration
//!   handle for an optional section name.
//! - `Methods::Accessors::Get::get<<T>>(<Key>) -> Result<T, String>`: reads the
//!   cached value for the section-qualified key (`<Section>.<Key>`, else
//!   `<Key>`) and deserializes it; refuses a key not loaded into the cache.
//! - `Methods::Accessors::Has::has(<Key>) -> bool`: whether the cache holds the
//!   section-qualified key (or the bare key).
//! - `Methods::Accessors::Prime::Prime(<Key>, <Value>)`: stores one value in
//!   the cache under the section-qualified key.
//! - `Methods::Transport::Refresh::Refresh() -> Result<(), String>`: sends
//!   `configuration:get` with `key: null` and the section, and replaces the
//!   cache with the returned object; refuses a missing transport, a transport
//!   error or a response that is not an object.
//! - `Methods::Transport::GetAsync::GetAsync<<T>>(<Key>) -> Result<T, String>`:
//!   sends `configuration:get` with the key and section and deserializes the
//!   response as `T`.
//! - `Methods::Transport::Update::update(<Key>, <Value>) -> Result<(),
//!   String>`: sends `configuration:update` as a fire-and-forget
//!   `SendNoResponse` notification, drops the cached value for the updated key
//!   (section-qualified and bare) so synchronous reads never serve a stale
//!   value, and returns `Ok(())`.
//! - `MUST` return an error from `GetAsync`, `Refresh` and `update` when no
//!   transport is wired (mechanism: `G!` with `Let_Some`).
//!
//! ## Limits
//!
//! - `get` and `has` are synchronous and consult only the in-memory cache; the
//!   cache is empty until `Refresh` or `Prime` fills it.
//! - `update` does not wait for Mountain to apply the change and discards
//!   transport errors after spawning; it invalidates the cached entry rather
//!   than writing the new value, so `get` refuses the key until `Refresh` or
//!   `Prime` reloads it.
//! - Section is optional; `None` is sent as `null` in the payload.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Methods`: `Accessors`, `Construction`, `Transport`.
//! - `Test`: the configuration tests.

pub mod Methods;

#[cfg(test)]
mod Test;

/// Workspace configuration
#[derive(Debug, Clone)]
pub struct WorkspaceSurfaceWorkspaceConfiguration {

	/// The configuration section name
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration) section:
		Option<String>,

	/// Optional transport to Mountain for live configuration calls.
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration) transport:
		Option<Arc<Transport>>,

	/// Cached values keyed by section-qualified name.
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration) cache:
		Arc<RwLock<BBTreeMap<String, serde_json::Value>>>,
}

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;

use serde_json;

use crate::Transport::Strategy::Transport::StrategyTransport as Transport;
