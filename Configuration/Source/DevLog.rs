//! # DevLog: tag-filtered development logging for Grove
//!
//! ## Contract
//!
//! - `dev_log!(<Tag>, <Format>, ...)`: logs a formatted message through
//!   `Console::DevLog` only when `<Tag>` is enabled by the `Trace` environment
//!   variable (`Trace=all` and `Trace=short` enable every tag; short mode
//!   aliases long paths and collapses consecutive identical lines).
//! - `NowNano() -> u64`: returns the shared `Console::Telemetry` timestamp in
//!   nanoseconds since the Unix epoch.
//! - `EmitOTLPSpan(<Name>, <StartNano>, <EndNano>, <Attributes>)`: emits a span
//!   through `Console::Telemetry::Span_Gated` with tier `"grove"` in debug
//!   builds only.
//! - `otel_span!(<Name>, <Start>, <Attributes>)` and `otel_span!(<Name>,
//!   <Start>)`: convenience wrappers that end the span at `NowNano()`.
//! - `MUST` print nothing when `Trace` is unset or does not enable `<Tag>`
//!   (mechanism: `Console::DevLog::IsEnabled` guard).
//!
//! ## Limits
//!
//! - `EmitOTLPSpan` returns immediately in release builds
//!   (`cfg!(debug_assertions)`).
//! - Does not configure tracing or export spans itself; it delegates to
//!   `Console::DevLog` and `Console::Telemetry`.

/// Log a tagged dev message. Only prints if the tag is enabled via
/// Trace.
///
/// In `short` mode: aliases long paths, deduplicates consecutive identical
/// lines.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {
		if Console::DevLog::IsEnabled($Tag) {
			Console::DevLog::Fn($Tag, &format!($($Argument)*));
		}
	};
}

/// Returns the current wall-clock time as nanoseconds since the Unix epoch
/// (shared `Console::Telemetry`).
pub fn NowNano() -> u64 { Console::Telemetry::Timestamp() }

/// Emit an OTLP span to the collector (default endpoint
/// `http://127.0.0.1:4318`), debug builds only; the shared
/// `Console::Telemetry` exporter does the POST.
pub fn EmitOTLPSpan(
	Name:&str,

	StartNano:u64,

	EndNano:u64,

	Attributes:&[(&str, &str)],
) {

	if !cfg!(debug_assertions) {
		return;
	}

	Console::Telemetry::Span_Gated(
		Name, "grove", StartNano, EndNano, Attributes, None, true,
	);
}

/// Convenience macro: emit an OTLP span for a Grove handler.
/// Usage: `otel_span!("grove:activate", StartNano, &[("extension", &ID)]);`
#[macro_export]
macro_rules! otel_span {

	($Name:expr, $Start:expr, $Attrs:expr) => {
		$crate::DevLog::EmitOTLPSpan(
			$Name,

			$Start,

			$crate::DevLog::NowNano(),

			$Attrs,
		)
	};

	($Name:expr, $Start:expr) => {
		$crate::DevLog::EmitOTLPSpan(
			$Name,

			$Start,

			$crate::DevLog::NowNano(),

			&[],
		)
	};
}
