//! # Host::Runtime::Lifecycle::State::LifecycleManager::Tests: lifecycle tests
//!
//! ## Contract
//!
//! - Covers callback failure records, suspend/reload, suspend/stop, error
//!   disposal and invalid-transition refusal.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here drives a real extension.

#[cfg(test)]
mod Tests {
	fn Manager() -> LifecycleManager { LifecycleManager::new() }

	#[tokio::test]
	async fn callback_failure_produces_error_and_failure_record() {
		let Manager = Manager();

		Manager
			.RegisterExtension("ext", LifecycleState::Created)
			.await
			.unwrap();

		Manager.RegisterCallback("ext", {
			let Eliminated:LifecycleCallback =
				Arc::new(|_, _, _| Err(anyhow::anyhow!("boom")));

			Eliminated
		});

		assert!(
			Manager
				.transition("ext", LifecycleEvent::Initialize)
				.await
				.is_err()
		);

		assert_eq!(Manager.GetState("ext").await, Some(LifecycleState::Error));

		let History = Manager.GetEventHistoryForExtension("ext").await;

		assert_eq!(History.len(), 1);

		let Record = &History[0];

		assert!(!Record.success);

		assert_eq!(Record.previous_state, LifecycleState::Created);

		assert_eq!(Record.new_state, LifecycleState::Error);

		assert_eq!(Record.event, LifecycleEvent::Initialize);

		assert!(
			Record
				.error
				.as_deref()
				.is_some_and(|Message| Message.contains("boom"))
		);
	}

	#[tokio::test]
	async fn suspended_reload_returns_to_running() {
		let Manager = Manager();

		Manager
			.RegisterExtension("ext", LifecycleState::Running)
			.await
			.unwrap();

		assert_eq!(
			Manager.transition("ext", LifecycleEvent::Suspend).await.unwrap(),

			LifecycleState::Suspending
		);

		assert_eq!(
			Manager.transition("ext", LifecycleEvent::Suspend).await.unwrap(),

			LifecycleState::Suspended
		);

		assert_eq!(
			Manager.transition("ext", LifecycleEvent::Reload).await.unwrap(),

			LifecycleState::Running
		);

		assert_eq!(
			Manager.GetState("ext").await,

			Some(LifecycleState::Running)
		);

		assert_eq!(Manager.GetEventHistoryForExtension("ext").await.len(), 3);
	}

	#[tokio::test]
	async fn suspended_stop_enters_stopping_and_stops() {
		let Manager = Manager();

		Manager
			.RegisterExtension("ext", LifecycleState::Suspended)
			.await
			.unwrap();

		assert_eq!(
			Manager.transition("ext", LifecycleEvent::Stop).await.unwrap(),

			LifecycleState::Stopping
		);

		assert_eq!(
			Manager.transition("ext", LifecycleEvent::Stop).await.unwrap(),

			LifecycleState::Stopped
		);
	}

	#[tokio::test]
	async fn error_can_be_disposed() {
		let Manager = Manager();

		Manager.RegisterExtension("ext", LifecycleState::Error).await.unwrap();

		assert_eq!(
			Manager.transition("ext", LifecycleEvent::Dispose).await.unwrap(),

			LifecycleState::Disposing
		);

		assert_eq!(
			Manager.transition("ext", LifecycleEvent::Dispose).await.unwrap(),

			LifecycleState::Disposed
		);
	}

	#[tokio::test]
	async fn invalid_transition_is_refused_without_side_effects() {
		let Manager = Manager();

		Manager
			.RegisterExtension("ext", LifecycleState::Created)
			.await
			.unwrap();

		assert!(
			Manager.transition("ext", LifecycleEvent::Start).await.is_err()
		);

		assert_eq!(
			Manager.GetState("ext").await,

			Some(LifecycleState::Created)
		);

		assert!(Manager.GetEventHistoryForExtension("ext").await.is_empty());
	}

	use std::sync::Arc;

	use crate::Host::Runtime::Lifecycle::{
		Event::LifecycleEvent::EventLifecycleEvent as LifecycleEvent,
		State::{
			LifecycleManager::{
				Contract::LifecycleCallback::ContractLifecycleCallback as LifecycleCallback,
				StateLifecycleManager as LifecycleManager,
			},
			LifecycleState::StateLifecycleState as LifecycleState,
		},
	};
}
