//! # Binary::Main::Entry::Methods: entry methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Dispatch`, `Modes`, `Transport` and
//!   `Validation`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Dispatch;

pub mod Modes;

pub mod Transport;

pub mod Validation;
