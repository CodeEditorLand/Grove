//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Commands: Commands built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Commands` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod GetCommands;
pub mod RegisterCommand;
pub mod RegisterTextEditorCommand;
pub mod ExecuteCommand;
