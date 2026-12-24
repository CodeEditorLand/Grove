//! # VSCode::CommandSurface::DebugNamespace::Methods::Registration: Registration methods
//!
//! ## Contract
//!
//! - Declares the children `RegisterDebugAdapterDescriptorFactory`,
//!   `RegisterDebugAdapterTrackerFactory`,
//!   `RegisterDebugConfigurationProvider`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod RegisterDebugAdapterDescriptorFactory;

pub mod RegisterDebugAdapterTrackerFactory;

pub mod RegisterDebugConfigurationProvider;
