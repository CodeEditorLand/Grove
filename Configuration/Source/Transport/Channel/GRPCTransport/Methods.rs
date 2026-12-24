//! # Transport::Channel::GRPCTransport::Methods: transport methods by category
//!
//! ## Contract
//!
//! - Declares the method categories `Accessors`, `Construction`, `Protocol`
//!   and `State`; each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Accessors;

pub mod Construction;

pub mod Protocol;

pub mod State;
