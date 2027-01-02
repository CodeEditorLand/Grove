//! # VSCode::WorkspaceSurface::WorkspaceConfiguration::Methods::Accessors::Full_Key: section-qualified key: `<Section>.<Key>` when a section is set, else `<Key>`
//!
//! ## Contract
//!
//! - section-qualified key: `<Section>.<Key>` when a section is set, else
//!   `<Key>`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceConfiguration {
	/// Section-qualified key: `<Section>.<Key>` when a section is set, else
	/// `<Key>`.
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceConfiguration) fn Full_Key(
		&self,

		key: &str,
	) -> String {
		match &self.section {
			Some(Section) if !Section.is_empty() => {
				format!("{}.{}", Section, key)
			},

			_ => key.to_string(),
		}
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration,
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
