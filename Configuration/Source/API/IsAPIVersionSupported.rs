//! # API::IsAPIVersionSupported: check a VS Code API version
//!
//! ## Contract
//!
//! - `Fn(<Version>) -> bool`: parses a semantic version and returns whether it
//!   lies in the inclusive range `MinVSCodeAPIVersion::Const..=
//!   MaxVSCodeAPIVersion::Const`.
//! - `MUST` parse the two static bounds once and reuse them on every call
//!   (mechanism: `LazyLock<Option<(Version, Version)>>`).
//! - Refuses an unparsable version, or an unparsable bound constant, by
//!   returning `false` (fail closed; mechanism: `match` on `parse`).
//!
//! ## Limits
//!
//! - Compares semantic versions only; it does not inspect the installed VS Code
//!   build.

/// Check if an API version is supported
pub fn Fn(version:&str) -> bool {
	let Some((Min, Max)) = Bounds.as_ref() else {
		return false;
	};

	match version.parse::<semver::Version>() {
		Ok(v) => v >= *Min && v <= *Max,

		Err(_) => false,
	}
}

/// The inclusive API range, parsed once from the static constants.
static Bounds:LazyLock<Option<(semver::Version, semver::Version)>> =
	LazyLock::new(|| {
		Some((
			MinVSCodeAPIVersion::Const.parse::<semver::Version>().ok()?,
			MaxVSCodeAPIVersion::Const.parse::<semver::Version>().ok()?,
		))
	});

use std::sync::LazyLock;

use super::{MaxVSCodeAPIVersion, MinVSCodeAPIVersion};
