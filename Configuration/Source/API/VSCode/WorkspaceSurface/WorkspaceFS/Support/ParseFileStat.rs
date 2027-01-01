//! # VSCode::WorkspaceSurface::WorkspaceFS::Support::ParseFileStat: parse file metadata
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> FileStat`: fills `ctime`, `mtime`, `type` and `size` from
//!   the reply, using zero for missing fields.
//!
//! ## Limits
//!
//! - Does not synthesize a file type from an unknown scheme.

/// Parse a `FileStat` reply, filling missing fields with zero.
pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceFS) fn Fn(
	Value: &serde_json::Value,
) -> FileStat {
	let Object = match Value {
		serde_json::Value::Object(Object) => Some(Object),

		_ => None,
	};

	let Field = |Names: &[&str]| -> u64 {
		Object
			.and_then(|Object| {
				Names
					.iter()
					.find_map(|Name| Object.get(*Name))
					.and_then(serde_json::Value::as_u64)
			})
			.unwrap_or(0)
	};

	FileStat {
		ctime: Field(&["ctime", "creationTime"]),

		mtime: Field(&["mtime", "modificationTime"]),

		r#type: Field(&["type", "fileType"]) as u32,

		size: Field(&["size"]),
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceFS::FileStat::WorkspaceFSFileStat as FileStat;
