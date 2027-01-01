//! # VSCode::CommandSurface::DebugNamespace::Methods::Breakpoints::RemoveLocalBreakpoints: Remove breakpoints from the local registry by id or exact value
//!
//! ## Contract
//!
//! - Remove breakpoints from the local registry by id or exact value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Remove breakpoints from the local registry by id or exact value.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) fn RemoveLocalBreakpoints(
		&self,

		Breakpoints:&[serde_json::Value],
	) {
		let Ok(mut Local) = self.breakpoints.write() else {
			return;
		};

		for Breakpoint in Breakpoints {
			let Key = Self::Breakpoint_Key(Breakpoint);

			Local.retain(|Existing| {
				Self::Breakpoint_Key(Existing) != Key && Existing != Breakpoint
			});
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
