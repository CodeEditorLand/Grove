//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation: activation lifecycle
//!
//! ## Contract
//!
//! - Declares `PerformActivation`, `RecordActivation`, `ShouldActivate`,
//!   `TriggerActivation`, `activate` and `deactivate`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod PerformActivation;

pub mod RecordActivation;

pub mod ShouldActivate;

pub mod TriggerActivation;

pub mod Activate;

pub mod Deactivate;
