//! # API::VSCode::CommandSurface::L10nNamespace: the L10nNamespace API surface
//!
//! ## Contract
//!
//! - `CommandSurfaceL10nNamespace`: the namespace state; each method has its
//!   own leaf under `Methods`.
//! - `Methods`: the namespace methods grouped by category.
//! - `Clone`/`Debug`/`Default`: the trait impls when present.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Localization namespace - the `vscode.l10n` surface.
#[derive(Debug, Clone)]
pub struct CommandSurfaceL10nNamespace {
	/// Optional transport to Mountain for forwarding requests.
	transport: Option<Arc<Transport>>,

	/// Cached localization bundle loaded from the environment.
	bundle: Arc<RwLock<Option<serde_json::Value>>>,
}

use std::sync::{Arc, RwLock};

use crate::Transport::Strategy::Transport::StrategyTransport as Transport;
