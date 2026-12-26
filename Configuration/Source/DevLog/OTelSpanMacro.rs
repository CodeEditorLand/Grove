//! # DevLog::OTelSpanMacro: the `otel_span!` macro
//!
//! ## Contract
//!
//! - `otel_span!(<Name>, <Start>, <Attributes>)` and `otel_span!(<Name>,
//!   <Start>)`: convenience wrappers that end the span at `NowNano::Fn()`.
//!
//! ## Limits
//!
//! - Exported at the crate root by `#[macro_export]`.

/// Convenience macro: emit an OTLP span for a Grove handler.
/// Usage: `otel_span!("grove:activate", StartNano, &[("extension", &ID)]);`
#[macro_export]
macro_rules! otel_span {

	($Name:expr, $Start:expr, $Attrs:expr) => {
		$crate::DevLog::EmitOTLPSpan::Fn(
			$Name,

			$Start,

			$crate::DevLog::NowNano::Fn(),

			$Attrs,
		)
	};

	($Name:expr, $Start:expr) => {
		$crate::DevLog::EmitOTLPSpan::Fn(
			$Name,

			$Start,

			$crate::DevLog::NowNano::Fn(),

			&[],
		)
	};
}
