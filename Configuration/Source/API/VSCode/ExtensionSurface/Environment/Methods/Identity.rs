//! # VSCode::ExtensionSurface::Environment::Methods::Identity: Identity methods
//!
//! ## Contract
//!
//! - Declares the children `AppHost`, `AppName`, `AppRoot`, `Language`,
//!   `MachineId`, `RemoteName`, `SessionId`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod AppHost;

pub mod AppName;

pub mod AppRoot;

pub mod Language;

pub mod MachineId;

pub mod RemoteName;

pub mod SessionId;
