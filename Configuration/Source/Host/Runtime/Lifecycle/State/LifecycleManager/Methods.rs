//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods: manager methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Construction`, `Queries`, `Registration`
//!   and `Transition`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Queries;

pub mod Registration;

pub mod Transition;
