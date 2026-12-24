//! # Host::Runtime::APIBridge::Arguments::Provider: provider argument parsers
//!
//! ## Contract
//!
//! - Declares `Arg_Provider_Id`, `Handle_Methods`, `Provider_Registration_Of`,
//!   `Provider_Request_Arguments` and `Provider_Request_Handle`.
//! - `MUST NOT` define a parser in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its parser.

pub mod Arg_Provider_Id;

pub mod Handle_Methods;

pub mod Provider_Registration_Of;

pub mod Provider_Request_Arguments;

pub mod Provider_Request_Handle;
