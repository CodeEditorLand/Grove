//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Construction: bridge constructors
//!
//! ## Contract
//!
//! - Declares `New`, `NewWithTransport` and `WithAPI`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod New;

pub mod NewWithTransport;

pub mod WithAPI;
