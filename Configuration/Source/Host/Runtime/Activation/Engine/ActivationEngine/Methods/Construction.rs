//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Construction: engine constructor
//!
//! ## Contract
//!
//! - Declares `New`: builds the engine over an extension manager and config.
//! - `MUST NOT` define a constructor in this file; the child owns it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its constructor.

pub mod New;
