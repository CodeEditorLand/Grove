//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::Breakpoint_Key: Key a breakpoint by `id` when present, else by its canonical JSON
//!
//! ## Contract
//!
//! - Key a breakpoint by `id` when present, else by its canonical JSON.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {
	/// Key a breakpoint by `id` when present, else by its canonical JSON.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) fn Breakpoint_Key(
		Breakpoint: &serde_json::Value,
	) -> String {
		Breakpoint
			.get("id")
			.and_then(serde_json::Value::as_str)
			.map(|ID| format!("id:{}", ID))
			.unwrap_or_else(|| format!("json:{}", Breakpoint))
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DebugNamespace::CommandSurfaceDebugNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
