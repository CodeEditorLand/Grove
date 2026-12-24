//! # DevLog::EmitOTLPSpan: emit an OTLP span
//!
//! ## Contract
//!
//! - `Fn(<Name>, <StartNano>, <EndNano>, <Attributes>)`: emits a span through
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with tier `"grove"` in
//!   debug builds only.
//!
//! ## Limits
//!
//! - Returns immediately in release builds (`cfg!(debug_assertions)`).

/// Emit an OTLP span to the collector (default endpoint
/// `http://127.0.0.1:4318`), debug builds only; the shared
/// `Console::Telemetry` exporter does the POST.
pub fn Fn(
	Name:&str,

	StartNano:u64,

	EndNano:u64,

	Attributes:&[(&str, &str)],
) {
	if !cfg!(debug_assertions) {
		return;
	}

	Console::Telemetry::Emit::Traces::Span_Gated::Fn(
		Name, "grove", StartNano, EndNano, Attributes, None, true,
	);
}
