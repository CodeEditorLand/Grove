//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Chat: Chat built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Chat` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod CreateChatParticipant;
