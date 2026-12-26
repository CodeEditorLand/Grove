//! # Binary::Build::ServiceRegister::Contract::HeartbeatHandle::Test: heartbeat handle tests
//!
//! ## Contract
//!
//! - Asserts `Stop` signals the loop and waits for its task to finish, and that
//!   dropping the handle without `Stop` aborts the task so it cannot keep
//!   running detached.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Uses synthetic tasks, not a live Mountain connection.

#[cfg(test)]
mod Test {
	/// Asserts `Stop` signals the loop and awaits the task to completion.
	#[tokio::test]
	async fn stop_signals_and_awaits_the_task() {
		let (StopTx, StopRx) = tokio::sync::oneshot::channel::<()>();

		let Finished = Arc::new(AtomicBool::new(false));

		let TaskFlag = Arc::clone(&Finished);

		let Task = tokio::spawn(async move {
			let _ = StopRx.await;

			TaskFlag.store(true, Ordering::SeqCst);
		});

		let Handle = HeartbeatHandle::new(StopTx, Task);

		Handle.Stop().await;

		assert!(
			Finished.load(Ordering::SeqCst),
			"Stop must wait until the loop task has exited"
		);
	}

	/// Asserts dropping the handle without `Stop` aborts the task, so it
	/// cannot keep running detached.
	#[tokio::test]
	async fn drop_aborts_the_task() {
		let (StopTx, _StopRx) = tokio::sync::oneshot::channel::<()>();

		let Dropped = Arc::new(AtomicBool::new(false));

		struct FlagOnDrop(Arc<AtomicBool>);

		impl Drop for FlagOnDrop {
			fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); }
		}

		let TaskFlag = Arc::clone(&Dropped);

		let Task = tokio::spawn(async move {
			let _Flag = FlagOnDrop(TaskFlag);

			std::future::pending::<()>().await;
		});

		// Let the task start and construct its drop guard before the handle is
		// dropped.
		tokio::task::yield_now().await;

		let Handle = HeartbeatHandle::new(StopTx, Task);

		drop(Handle);

		let Deadline =
			tokio::time::Instant::now() + std::time::Duration::from_secs(2);

		while !Dropped.load(Ordering::SeqCst)
			&& tokio::time::Instant::now() < Deadline
		{
			tokio::task::yield_now().await;
		}

		assert!(
			Dropped.load(Ordering::SeqCst),
			"dropping the handle must abort the heartbeat task"
		);
	}

	use std::sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	};

	use super::super::Struct as HeartbeatHandle;
}
