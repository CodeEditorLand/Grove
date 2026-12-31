//! # VSCode::ExtensionSurface::Environment::Test: Environment tests
//!
//! ## Contract
//!
//! - Covers the desktop environment defaults.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here talks to a live Mountain host.

#[cfg(test)]
mod Test {
	#[test]
	fn EnvironmentReportsDesktopDefaults() {
		let Env = Environment::new();

		assert_eq!(Env.AppName(), "VS Code");

		assert_eq!(Env.URIScheme(), "vscode");

		assert!(!Env.Language().is_empty());
	}

	use crate::API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment as Environment;
}
