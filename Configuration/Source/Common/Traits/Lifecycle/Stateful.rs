//! # Common::Traits::Lifecycle::Stateful: state contract
//!
//! ## Contract
//!
//! - `LifecycleStateful`: associated `State: Clone` plus `state`, `SetState`
//!   and `RestoreState`.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects with observable state.
pub trait LifecycleStateful {
	/// The state type.
	type State: Clone;

	/// Returns the current state.
	fn state(&self) -> Self::State;

	/// Sets the state.
	fn SetState(&mut self, state: Self::State) -> anyhow::Result<()>;

	/// Restores the state from a previous snapshot.
	fn RestoreState(&mut self, state: Self::State) -> anyhow::Result<()>;
}
