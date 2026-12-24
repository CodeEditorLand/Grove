//! # Common::Traits::Lifecycle: configuration and lifecycle traits
//!
//! ## Contract
//!
//! - Declares `Configurable`, `Resettable`, `Disposable`, `ContextClone`,
//!   `Stateful`, `Observable` and `Validatable`.
//! - `MUST NOT` define a trait in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its trait.

pub mod Configurable;

pub mod ContextClone;

pub mod Disposable;

pub mod Observable;

pub mod Resettable;

pub mod Stateful;

pub mod Validatable;
