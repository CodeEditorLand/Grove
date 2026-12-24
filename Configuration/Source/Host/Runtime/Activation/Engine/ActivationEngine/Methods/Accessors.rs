//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Accessors: engine accessors
//!
//! ## Contract
//!
//! - Declares `Events`, `GetActivationHistory`,
//!   `GetActivationHistoryForExtension` and `MaxConcurrentActivations`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Events;

pub mod GetActivationHistory;

pub mod GetActivationHistoryForExtension;

pub mod MaxConcurrentActivations;
