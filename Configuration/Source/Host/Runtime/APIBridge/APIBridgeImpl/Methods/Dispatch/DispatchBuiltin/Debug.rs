//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Debug: Debug built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Debug` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod RegisterDebugConfigurationProvider;
pub mod RegisterDebugAdapterDescriptorFactory;
pub mod RegisterDebugAdapterTrackerFactory;
pub mod StartDebugging;
pub mod StopDebugging;
pub mod ActiveDebugSession;
pub mod ActiveDebugConsole;
pub mod ActiveStackItem;
pub mod Breakpoints;
pub mod AddBreakpoints;
pub mod RemoveBreakpoints;
pub mod AsDebugSourceUri;
pub mod OnDidStartDebugSession;
pub mod OnDidTerminateDebugSession;
pub mod OnDidChangeBreakpoints;
pub mod OnDidChangeActiveDebugSession;
pub mod OnDidChangeActiveStackItem;
pub mod OnDidReceiveDebugSessionCustomEvent;
