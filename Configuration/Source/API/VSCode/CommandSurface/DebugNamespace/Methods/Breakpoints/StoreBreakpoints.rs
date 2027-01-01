//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::StoreBreakpoints: Insert or replace breakpoints in the local registry
//!
//! ## Contract
//!
//! - Insert or replace breakpoints in the local registry.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Insert or replace breakpoints in the local registry.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) fn StoreBreakpoints(
		&self,

		Breakpoints:&[serde_json::Value],
	) {
		let Ok(mut Local) = self.breakpoints.write() else {
			return;
		};

		for Breakpoint in Breakpoints {
			let Key = Self::Breakpoint_Key(Breakpoint);

			if let Some(Existing) = Local
				.iter_mut()
				.find(|Existing| Self::Breakpoint_Key(*Existing) == Key)

			{
				*Existing = Breakpoint.clone();
			} else {
				Local.push(Breakpoint.clone());
			}
		}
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
