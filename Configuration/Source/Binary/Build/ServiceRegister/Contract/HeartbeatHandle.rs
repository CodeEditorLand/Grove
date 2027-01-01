//! # Binary::Build::ServiceRegister::Contract::HeartbeatHandle: handle that stops the heartbeat loop
//!
//! ## Contract
//!
//! - `ContractHeartbeatHandle`: owns the stop signal and the spawned heartbeat
//!   task returned by `Methods::StartHeartbeatLoop`.
//! - `Struct::Stop(self)`: async; sends the stop signal, waits for the loop
//!   task to exit (including any in-flight heartbeat) and consumes the handle.
//!   The loop sends no further heartbeat once the stop signal is observed.
//! - `Drop`: sends the stop signal and aborts the task, so a handle dropped
//!   without `Stop` cannot leave a detached heartbeat loop running.
//!
//! ## Limits
//! - Classification: operational RAII handle (oneshot stop sender + task join
//!   handle), not a Container row.
//!
//! - `Stop` waits for an in-flight heartbeat request to finish; it does not
//!   cancel a request already sent to Mountain.
//! - Dropping the handle aborts the task rather than awaiting its exit.

#[cfg(test)]
mod Test;

/// Handle that stops the heartbeat loop and owns its spawned task.
pub struct ContractHeartbeatHandle {
	/// Sends the stop signal; `None` once stopped or dropped.
	stop: Option<tokio::sync::oneshot::Sender<()>>,

	/// The spawned heartbeat task; `None` once awaited or aborted.
	task: Option<tokio::task::JoinHandle<()>>,
}

impl ContractHeartbeatHandle {
	/// Builds a handle from the loop's stop signal and task.
	pub(in crate::Binary::Build::ServiceRegister) fn new(
		stop: tokio::sync::oneshot::Sender<()>,

		task: tokio::task::JoinHandle<()>,
	) -> Self {
		Self { stop: Some(stop), task: Some(task) }
	}

	/// Stops the heartbeat loop and waits for its task to exit.
	pub async fn Stop(mut self) {
		if let Some(stop) = self.stop.take() {
			let _ = stop.send(());
		}

		if let Some(task) = self.task.take() {
			let _ = task.await;
		}
	}
}

impl Drop for ContractHeartbeatHandle {
	fn drop(&mut self) {
		if let Some(stop) = self.stop.take() {
			let _ = stop.send(());
		}

		if let Some(task) = self.task.take() {
			task.abort();
		}
	}
}
