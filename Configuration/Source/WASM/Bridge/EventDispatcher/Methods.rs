//! # WASM::Bridge::EventDispatcher::Methods: dispatcher methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Construction`, `Dispatch`, `Provider` and
//!   `Registry`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Dispatch;

pub mod Provider;

pub mod Registry;
