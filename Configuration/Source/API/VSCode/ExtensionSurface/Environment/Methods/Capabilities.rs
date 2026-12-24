//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities: Capabilities methods
//!
//! ## Contract
//!
//! - Declares the children `IsMobile`, `IsNewAppInstall`, `IsPortable`,
//!   `IsTelemetryEnabled`, `IsWeb`, `LogLevel`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod IsMobile;

pub mod IsNewAppInstall;

pub mod IsPortable;

pub mod IsTelemetryEnabled;

pub mod IsWeb;

pub mod LogLevel;
