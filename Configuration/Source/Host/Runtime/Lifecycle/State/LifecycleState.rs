//! # Host::Runtime::Lifecycle::State::LifecycleState: lifecycle state for extensions
//!
//! ## Contract
//!
//! - States `Created`, `Initializing`, `Running`, `Suspending`, `Suspended`,
//!   `Stopping`, `Stopped`, `Disposing`, `Disposed` and `Error`.
//! - `MUST` be `Copy` and serialize as the variant names.
//!
//! ## Limits
//!
//! - `Error` is produced when a transition callback fails; an extension in
//!   `Error` can still be disposed (`Error + Dispose -> Disposing`).

/// Lifecycle state for extensions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StateLifecycleState {

	/// Extension has been created but not initialized
	Created,

	/// Extension is being initialized
	Initializing,

	/// Extension is active and running
	Running,

	/// Extension is being suspended
	Suspending,

	/// Extension is suspended
	Suspended,

	/// Extension is being stopped
	Stopping,

	/// Extension has been stopped
	Stopped,

	/// Extension is being disposed
	Disposing,

	/// Extension has been disposed
	Disposed,

	/// Extension is in an error state
	Error,
}

use serde::{Deserialize, Serialize};
