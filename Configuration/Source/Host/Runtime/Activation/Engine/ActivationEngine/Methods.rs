//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods: methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Accessors`, `Activation`, `Construction`
//!   and `Dispatch`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Accessors;

pub mod Activation;

pub mod Construction;

pub mod Dispatch;
