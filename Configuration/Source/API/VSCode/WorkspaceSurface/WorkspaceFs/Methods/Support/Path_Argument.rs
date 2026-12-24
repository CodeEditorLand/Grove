//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Support::Path_Argument: Build the positional argument Mountain's `PathExtraction` accepts
//!
//! ## Contract
//!
//! - Build the positional argument Mountain's `PathExtraction` accepts.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Build the positional argument Mountain's `PathExtraction` accepts.
	///
	/// `file://` URIs travel as `{ external }` so the host strips the scheme
	/// and normalises Windows drive paths; plain paths travel as `{ fsPath }`
	/// and are used verbatim. Other schemes have no `file:*` backend, so they
	/// are refused explicitly instead of being treated as a relative path.
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceFs) fn Path_Argument(
		uri:&str,

		method:&str,
	) -> Result<serde_json::Value, String> {
		if uri.starts_with("file:") {
			let Rest = uri.strip_prefix("file:").unwrap_or("");

			let Normalized = if Rest.starts_with("//") {
				uri.to_string()
			} else if Rest.starts_with('/') {
				format!("file://{}", Rest)
			} else {
				format!("file:///{}", Rest)
			};

			return Ok(serde_json::json!({ "external": Normalized }));
		}

		if let Some((Prefix, _Rest)) = uri.split_once(':') {
			let IsDrive =
				Prefix.len() == 1 && Prefix.as_bytes()[0].is_ascii_alphabetic();

			let IsPathLike = Prefix.contains('/') || Prefix.contains('\\');

			if !Prefix.is_empty() && !IsDrive && !IsPathLike {
				return Err(format!(
					"{}: URI scheme '{}' has no host file handler",
					method, Prefix
				));
			}
		}

		Ok(serde_json::json!({ "fsPath": uri }))
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Struct;

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
