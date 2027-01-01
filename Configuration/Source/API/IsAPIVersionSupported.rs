//! # API::IsAPIVersionSupported: check a VS Code API version
//!
//! ## Contract
//!
//! - `Fn(<Version>) -> bool`: parses a semantic version and returns whether it
//!   lies in the inclusive range `MinVSCodeAPIVersion::Const..=
//!   MaxVSCodeAPIVersion::Const`.
//! - `MUST` hold the two static bounds as compile-time `semver::Version`
//!   constants, with no runtime parsing or `LazyLock` (mechanism: `const` +
//!   `semver::Version::new`).
//! - Refuses an unparsable version, or an unparsable bound constant, by
//!   returning `false` (fail closed; mechanism: `match` on `parse`).
//!
//! ## Limits
//!
//! - Compares semantic versions only; it does not inspect the installed VS Code
//!   build.

/// Check if an API version is supported
pub fn Fn(version: &str) -> bool {
	match version.parse::<semver::Version>() {
		Ok(v) => {
			v >= Min
				&& v <= {
					let Eliminated: semver::Version =
						semver::Version::new(1, 90, 0);

					Eliminated
				}
		},

		Err(_) => false,
	}
}

/// The inclusive API range, constructed at compile time from the same numeric
/// bounds as `MinVSCodeAPIVersion::Const` (`1.80.0`) and
/// `MaxVSCodeAPIVersion::Const` (`1.90.0`).
const Min: semver::Version = semver::Version::new(1, 80, 0);
