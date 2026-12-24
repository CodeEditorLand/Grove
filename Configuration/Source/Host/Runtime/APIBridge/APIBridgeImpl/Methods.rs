//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods: bridge methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Construction`, `Dispatch`, `Handle`,
//!   `HandleState`, `Provider`, `Registration`, `Session` and `Subscription`;
//!   each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Dispatch;

pub mod Handle;

pub mod HandleState;

pub mod Provider;

pub mod Registration;

pub mod Session;

pub mod Subscription;
