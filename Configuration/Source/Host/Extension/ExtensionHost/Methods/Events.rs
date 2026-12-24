//! # Host::Extension::ExtensionHost::Methods::Events: host event delivery
//!
//! ## Contract
//!
//! - Declares `DispatchEvent`, `DispatchMountainProviderRequest`, `EmitEvent`
//!   and `InvokeProviderCallback`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod DispatchEvent;

pub mod DispatchMountainProviderRequest;

pub mod EmitEvent;

pub mod InvokeProviderCallback;
