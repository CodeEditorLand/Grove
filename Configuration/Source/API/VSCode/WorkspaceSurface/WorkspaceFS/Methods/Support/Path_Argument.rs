//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Support::Path_Argument: Build the positional argument Mountain's `PathExtraction` accepts
//!
//! ## Contract
//!
//! - Build the positional argument Mountain's `PathExtraction` accepts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// Build the positional argument Mountain's `PathExtraction` accepts.
	///
	/// `file://` URIs travel as `{ external }` so the host strips the scheme
	/// and normalises Windows drive paths; plain paths travel as `{ fsPath }`
	/// and are used verbatim. Other schemes have no `file:*` backend, so they
	/// are refused explicitly instead of being treated as a relative path.
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceFS) fn Path_Argument(
		uri:&str,

		method:&str,
	) -> Result<serde_json::Value, String> {
		match Hosted::URL::Scheme::Fn(uri).as_deref() {
			Some("file") => {
				let Rest =
					uri.split_once(':').map(|(_, Tail)| Tail).unwrap_or("");

				return Ok(
					serde_json::json!({ "external": (if Rest.starts_with("//") {
					uri.to_string()
				} else if Rest.starts_with('/') {
					Hosted::URL::File::Fn(Rest)
				} else {
					format!("file:///{}", Rest)
				}) }),
				);
			},

			Some(_) => {
				let Prefix =
					uri.split_once(':').map(|(Head, _)| Head).unwrap_or(uri);

				return Err(format!(
					"{}: URI scheme '{}' has no host file handler",

					method, Prefix
				));
			},

			None => {},
		}

		Ok(serde_json::json!({ "fsPath": uri }))
	}
}

use std::sync::Arc;

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceFS::WorkspaceSurfaceWorkspaceFS,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
