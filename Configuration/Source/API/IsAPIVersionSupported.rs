//! # API::IsAPIVersionSupported: check a VS Code API version
//!
//! ## Contract
//!
//! - `Fn(<Version>) -> bool`: parses a semantic version and returns whether it
//!   lies in the inclusive range `MinVSCodeAPIVersion::Const..=
//!   MaxVSCodeAPIVersion::Const`.
//! - Refuses an unparsable version by returning `false` (mechanism: `match` on
//!   `parse`).
//!
//! ## Limits
//!
//! - Compares semantic versions only; it does not inspect the installed VS Code
//!   build.

/// Check if an API version is supported
pub fn Fn(version:&str) -> bool {

	match version.parse::<semver::Version>() {
		Ok(v) => {
			v >= MinVSCodeAPIVersion::Const.parse::<semver::Version>().unwrap()

				&& v <= MaxVSCodeAPIVersion::Const
					.parse::<semver::Version>()
					.unwrap()
		},

		Err(_) => false,
	}
}

use super::{MaxVSCodeAPIVersion, MinVSCodeAPIVersion};
