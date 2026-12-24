//! # VSCode::ExtensionSurface::Environment::Methods::Platform: Platform methods
//!
//! ## Contract
//!
//! - Declares the children `GetEnvVar`, `IsLinux`, `IsMac`, `IsWindows`,
//!   `Shell`, `UiKind`, `UriScheme`; each leaf holds one single-method `impl
//!   Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod GetEnvVar;

pub mod IsLinux;

pub mod IsMac;

pub mod IsWindows;

pub mod Shell;

pub mod UiKind;

pub mod UriScheme;
