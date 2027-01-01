//! # VSCode::ExtensionSurface::Environment::Methods::Identity::MachineID: Get the machine identifier as a stable digest of the host name
//!
//! ## Contract
//!
//! - Get the machine identifier as a stable digest of the host name.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {
	/// Get the machine identifier as a stable digest of the host name.
	///
	/// Mirrors Mountain's `Environment::GetMachineID`: the host name is
	/// hashed with `DefaultHasher` so the identifier is stable across calls
	/// and processes without exposing the machine name in clear text. An
	/// explicit `VSCODE_MACHINE_ID` wins verbatim.
	pub fn MachineID(&self) -> String {
		use std::{
			collections::hash_map::DefaultHasher,
			hash::{Hash, Hasher},
		};

		Hosted::Environment::Read::String("VSCODE_MACHINE_ID").unwrap_or_else(
			|| {
				let Host = Hosted::Environment::Read::String("COMPUTERNAME")
					.or_else(|| Hosted::Environment::Read::String("HOSTNAME"))
					.unwrap_or_default();

				let Seed = match Host.is_empty() {
					true => "machine".to_string(),

					false => Host.to_lowercase(),
				};

				let mut Hasher = DefaultHasher::new();

				Seed.hash(&mut Hasher);

				format!("grove-{:016x}", Hasher.finish())
			},
		)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
