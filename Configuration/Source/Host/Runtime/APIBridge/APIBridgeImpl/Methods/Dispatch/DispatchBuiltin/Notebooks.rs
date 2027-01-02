//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Notebooks: Notebooks built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Notebooks` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod RegisterNotebookSerializer;
pub mod CreateNotebookController;
pub mod CreateRendererMessaging;
pub mod RegisterNotebookCellStatusBarItemProvider;
pub mod CreateNotebookControllerDetectionTask;
pub mod RegisterKernelSourceActionProvider;
