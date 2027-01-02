//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Entry: typed dispatch table row
//!
//! ## Contract
//!
//! - `Struct { Patterns, Handler }`: one original built-in arm with its ordered
//!   method patterns (`&["..."]`) and the one-arm handler leaf for that arm.
//!
//! ## Limits
//!
//! - Pure table row; lookup and ordering are owned by `Fn` and `Table`.

/// One typed dispatch row: an arm's ordered patterns and its handler leaf.
pub(in crate::Host::Runtime::APIBridge) struct Struct {
	/// Ordered method patterns of one original match arm.
	pub(in crate::Host::Runtime::APIBridge) Patterns: &'static [&'static str],

	/// One-arm handler leaf for those patterns.
	pub(in crate::Host::Runtime::APIBridge) Handler: super::Handler::Type,
}
