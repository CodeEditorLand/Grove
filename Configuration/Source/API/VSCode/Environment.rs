//! # VSCode::Environment: the `vscode.env` surface
//!
//! ## Contract
//!
//! - `GetEnvVar(<Name>) -> Option<String>`: returns the process environment
//!   value, or `None` when unset or not valid Unicode.
//! - `IsWindows()`, `IsMac()`, `IsLinux() -> bool`: report the target the
//!   binary was compiled for via `cfg!`.
//! - `AppName() -> String`: returns the constant `"VS Code"`.
//! - `AppRoot() -> Option<String>`: returns `VSCODE_APP_ROOT` when set.
//! - `AppHost() -> String`: returns `VSCODE_APP_HOST`, else `"desktop"`.
//! - `Language() -> String`: returns `VSCODE_LANGUAGE`, else `LANG`/`LC_ALL`
//!   without its locale suffix, else `"en"`.
//! - `MachineId() -> String` / `SessionId() -> String`: return
//!   `VSCODE_MACHINE_ID` / `VSCODE_SESSION_ID` when set, else stable
//!   placeholders (`"grove-machine"` / `"grove-session"`).
//! - `RemoteName() -> Option<String>`: returns `VSCODE_REMOTE_NAME` when set.
//! - `Shell() -> String`: returns `SHELL` (Unix) or `COMSPEC` (Windows), else
//!   `"sh"`.
//! - `UiKind() -> String`: returns `VSCODE_UI_KIND`, else `"desktop"`.
//! - `UriScheme() -> String`: returns `"vscode"`.
//! - `LogLevel() -> String`: returns `VSCODE_LOG_LEVEL`, else `"info"`.
//! - `IsNewAppInstall()`, `IsTelemetryEnabled()`, `IsPortable()`, `IsWeb()` and
//!   `IsMobile() -> bool`: environment-derived capability flags (`true` only
//!   for telemetry by default).
//!
//! ## Limits
//!
//! - Reports the compile-time target, not the runtime platform.
//! - Does not validate or normalise environment values; `AppName` is a
//!   constant, not read from configuration.
//! - Does not implement the `env.clipboard`, `env.openExternal` or
//!   `env.asExternalUri` capabilities; those need a host UI round-trip.

/// Environment namespace
#[derive(Debug, Clone)]
pub struct Environment;

impl Environment {
	/// Create a new Environment instance
	pub fn new() -> Self { Self }

	/// Get an environment variable; `None` when unset or not valid Unicode.
	pub fn GetEnvVar(&self, name:String) -> Option<String> {
		std::env::var(name).ok()
	}

	/// Check if running on a specific platform (compile-time target).
	pub fn IsWindows(&self) -> bool { cfg!(windows) }

	/// Check if running on macOS (compile-time target).
	pub fn IsMac(&self) -> bool { cfg!(target_os = "macos") }

	/// Check if running on Linux (compile-time target).
	pub fn IsLinux(&self) -> bool { cfg!(target_os = "linux") }

	/// Get the app name; always `"VS Code"`.
	pub fn AppName(&self) -> String { "VS Code".to_string() }

	/// Get the app root from `VSCODE_APP_ROOT`; `None` when unset.
	pub fn AppRoot(&self) -> Option<String> {
		std::env::var("VSCODE_APP_ROOT").ok()
	}

	/// Get the application host kind (`desktop`, `web` or `cli`).
	pub fn AppHost(&self) -> String {
		std::env::var("VSCODE_APP_HOST")
			.unwrap_or_else(|_| "desktop".to_string())
	}

	/// Get the display language identifier.
	pub fn Language(&self) -> String {
		if let Ok(Language) = std::env::var("VSCODE_LANGUAGE") {
			if !Language.is_empty() {
				return Language;
			}
		}

		for Name in ["LANG", "LC_ALL", "LC_MESSAGES"] {
			if let Ok(Value) = std::env::var(Name) {
				let Base = Value
					.split('.')
					.next()
					.unwrap_or("")
					.split('@')
					.next()
					.unwrap_or("")
					.replace('_', "-");

				if !Base.is_empty()
					&& Base.as_str() != "C"
					&& Base.as_str() != "POSIX"
				{
					return Base;
				}
			}
		}

		"en".to_string()
	}

	/// Get the machine identifier.
	pub fn MachineId(&self) -> String {
		std::env::var("VSCODE_MACHINE_ID")
			.unwrap_or_else(|_| "grove-machine".to_string())
	}

	/// Get the current session identifier.
	pub fn SessionId(&self) -> String {
		std::env::var("VSCODE_SESSION_ID")
			.unwrap_or_else(|_| "grove-session".to_string())
	}

	/// Get the remote authority name, if any.
	pub fn RemoteName(&self) -> Option<String> {
		std::env::var("VSCODE_REMOTE_NAME").ok()
	}

	/// Get the default shell path.
	pub fn Shell(&self) -> String {
		let Name = if cfg!(windows) { "COMSPEC" } else { "SHELL" };

		std::env::var(Name).unwrap_or_else(|_| "sh".to_string())
	}

	/// Get the UI kind (`desktop` or `web`).
	pub fn UiKind(&self) -> String {
		std::env::var("VSCODE_UI_KIND")
			.unwrap_or_else(|_| "desktop".to_string())
	}

	/// Get the URI scheme used for this host.
	pub fn UriScheme(&self) -> String { "vscode".to_string() }

	/// Get the current log level.
	pub fn LogLevel(&self) -> String {
		std::env::var("VSCODE_LOG_LEVEL").unwrap_or_else(|_| "info".to_string())
	}

	/// Whether this is a fresh install.
	pub fn IsNewAppInstall(&self) -> bool {
		std::env::var("VSCODE_NEW_INSTALL")
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}

	/// Whether telemetry is enabled.
	pub fn IsTelemetryEnabled(&self) -> bool {
		std::env::var("VSCODE_TELEMETRY_ENABLED")
			.map(|Value| Value != "0" && !Value.eq_ignore_ascii_case("false"))
			.unwrap_or(true)
	}

	/// Whether the application is portable.
	pub fn IsPortable(&self) -> bool {
		std::env::var("VSCODE_PORTABLE")
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}

	/// Whether this host runs in a browser.
	pub fn IsWeb(&self) -> bool { self.UiKind() == "web" }

	/// Whether this host runs on a mobile device.
	pub fn IsMobile(&self) -> bool {
		std::env::var("VSCODE_IS_MOBILE")
			.map(|Value| Value == "1" || Value.eq_ignore_ascii_case("true"))
			.unwrap_or(false)
	}
}

impl Default for Environment {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn EnvironmentReportsDesktopDefaults() {
		let Env = Environment::new();

		assert_eq!(Env.AppName(), "VS Code");

		assert_eq!(Env.UriScheme(), "vscode");

		assert!(!Env.Language().is_empty());
	}
}
