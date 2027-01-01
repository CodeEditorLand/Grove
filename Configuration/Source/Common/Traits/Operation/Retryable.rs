//! # Common::Traits::Operation::Retryable: retry contract
//!
//! ## Contract
//!
//! - `Trait::ExecuteWithRetry(<Operation>, <MaxRetries>, <DelayMs>) ->
//!   anyhow::Result<T>`: retries until success or exhaustion, sleeping
//!   `delay_ms` between attempts.
//!
//! ## Limits
//!
//! - Uses blocking `std::thread::sleep` and attempts `max_retries + 1` times.

/// Trait for operations that can be retried on failure.
pub trait OperationRetryable {

	/// Executes an operation with retry logic.
	///
	/// ## Parameters
	///
	/// * `operation` - The operation to execute.
	/// * `max_retries` - Maximum number of retry attempts.
	/// * `delay_ms` - Delay between retries in milliseconds.
	///
	/// ## Returns
	///
	/// The operation result, or an error after all retries are exhausted.
	fn ExecuteWithRetry<F, T, E>(
		&self,

		mut operation:F,

		max_retries:u32,

		delay_ms:u64,
	) -> anyhow::Result<T>
	where
		F: FnMut() -> Result<T, E> + Send,

		E: std::fmt::Display + Send + 'static,

		T: Send, {
		let mut last_error = None;

		for attempt in 0..=max_retries {
			match operation() {
				Ok(result) => return Ok(result),

				Err(e) => {
					last_error = Some(e.to_string());

					if attempt < max_retries {
						std::thread::sleep(std::time::Duration::from_millis(
							delay_ms,
						));
					}
				},
			}
		}

		Err(anyhow::anyhow!(
			"Operation failed after {} attempts: {}",

			max_retries + 1,

			last_error.unwrap_or_else(|| "Unknown error".to_string())
		))
	}
}
