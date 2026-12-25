//! # VSCode::ExtensionSurface::Environment::Methods::Platform: Platform methods
//!
//! ## Contract
//!
//! - Declares the children `GetEnvVar`, `IsLinux`, `IsMac`, `IsWindows`,
//!   `Shell`, `UIKind`, `URIScheme`; each leaf holds one single-method `impl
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

pub mod UIKind;

pub mod URIScheme;
