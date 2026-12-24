//! # WASM::Bridge::HostBridge::Methods: host bridge methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Callback`, `Construction`, `Invocation`
//!   and `Registration`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Callback;

pub mod Construction;

pub mod Invocation;

pub mod Registration;
