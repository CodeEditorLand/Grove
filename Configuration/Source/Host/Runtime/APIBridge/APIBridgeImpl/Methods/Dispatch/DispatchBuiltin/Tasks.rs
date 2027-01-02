//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Tasks: Tasks built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Tasks` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod RegisterTaskProvider;
pub mod ExecuteTask;
pub mod FetchTasks;
pub mod TaskExecutions;
pub mod OnDidStartTask;
pub mod OnDidEndTask;
pub mod OnDidStartTaskProcess;
pub mod OnDidEndTaskProcess;
