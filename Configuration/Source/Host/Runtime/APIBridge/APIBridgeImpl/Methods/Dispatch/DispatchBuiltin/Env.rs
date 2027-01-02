//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Env: Env built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Env` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod AppName;
pub mod AppRoot;
pub mod AppHost;
pub mod Language;
pub mod MachineId;
pub mod SessionId;
pub mod RemoteName;
pub mod Shell;
pub mod UiKind;
pub mod UriScheme;
pub mod LogLevel;
pub mod IsMac;
pub mod IsWindows;
pub mod IsLinux;
pub mod IsNewAppInstall;
pub mod IsTelemetryEnabled;
pub mod IsPortable;
pub mod IsWeb;
pub mod IsMobile;
pub mod GetEnvVar;
pub mod CreateTelemetryLogger;
pub mod ClipboardReadText;
pub mod ClipboardWriteText;
pub mod OpenExternal;
pub mod AsExternalUri;
pub mod TelemetryLoggerLogUsage;
pub mod TelemetryLoggerEntries;
pub mod TelemetryLoggerOnDidChangeLogLevel;
