//! # Host::Runtime::APIBridge::Arguments: bridge argument parsers
//!
//! ## Contract
//!
//! - Declares `Bytes`, `Document`, `Provider` and `Scalar`: the `Arg_*` parsers
//!   and provider-request helpers, grouped by argument family.
//! - `MUST NOT` define a function in this file; each child owns one parser.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its parsers.

pub mod Bytes;

pub mod Document;

pub mod Provider;

pub mod Scalar;
