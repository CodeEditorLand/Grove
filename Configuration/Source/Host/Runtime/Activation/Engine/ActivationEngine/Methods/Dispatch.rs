//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Dispatch: event and provider dispatch
//!
//! ## Contract
//!
//! - Declares `CallProvider`, `DispatchEvent` and `DispatchEventToActive`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CallProvider;

pub mod DispatchEvent;

pub mod DispatchEventToActive;
