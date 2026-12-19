//! # DevLog: tag-filtered development logging for Grove
//!
//! ## What this is
//!
//! Development logging controlled by the `Trace` environment variable with the
//! same tags Mountain (Rust) and Wind/Sky (TypeScript) use (`grove`, `wasm`,
//! `transport`, `grpc`, `extensions`, `lifecycle`, `config`, `ipc`, `vfs`,
//! `storage` and the rest); `Trace=all` enables everything, `Trace=short`
//! enables everything with `$APP` path aliasing, duplicate counting and
//! compressed Rust log targets.
//!
//! `otel_span!` emits a span for this tier through the shared
//! `Console::Telemetry` exporter (service `land-editor-grove`, scope
//! `land.grove`).
//!
//! ## What it refuses
//!
//! - Silent by default: with `Trace` unset nothing is printed; a tag not listed
//!   is not enabled.
//! | `commands`    | Command registry: execute, getAll                    |
//! | `exthost`     | Extension host: create, start, kill, exit info       |
//! | `model`       | Text model: open, close, get, updateContent          |
//! | `output`      | Output channels: create, append, show                |
//! | `bootstrap`   | Effect-TS bootstrap stages                           |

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

/// Emit an OTLP span to the collector (Jaeger at 127.0.0.1:4318), debug
/// builds only; the shared `Console::Telemetry` exporter does the POST.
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
		Name,
		"grove",
		StartNano,
		EndNano,
		Attributes,
		None,
		true,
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
