//! # Common::Traits::Lifecycle::Observable: event subscription contract
//!
//! ## Contract
//!
//! - `LifecycleObservable`: associated `Event` type plus `subscribe` and
//!   `unsubscribe`.
//!
//! ## Limits
//!
//! - Provides no implementation; implementors own their behaviour.

/// Trait for objects that can emit events.
pub trait LifecycleObservable {
	/// The event type.
	type Event;

	/// Subscribes to events with the given callback.
	fn subscribe(&self, callback: fn(Self::Event)) -> anyhow::Result<()>;

	/// Unsubscribes from all events.
	fn unsubscribe(&self) -> anyhow::Result<()>;
}
