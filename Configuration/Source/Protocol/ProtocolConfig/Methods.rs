//! # Protocol::ProtocolConfig::Methods: config constructors and builders
//!
//! ## Contract
//!
//! - Declares `New`, `WithCompression`, `WithConnectionTimeout`,
//!   `WithHeartbeatInterval`, `WithMountainEndpoint` and `WithTLS`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod New;

pub mod WithCompression;

pub mod WithConnectionTimeout;

pub mod WithHeartbeatInterval;

pub mod WithMountainEndpoint;

pub mod WithTLS;
