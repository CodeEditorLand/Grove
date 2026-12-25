//! # DevLog: tag-filtered development logging for Grove
//!
//! ## Contract
//!
//! - `dev_log!(<Tag>, <Format>, ...)`: logs a formatted message through
//!   `Console::DevLog::Write::Fn::Fn` only when `<Tag>` is enabled by the
//!   `Trace` environment variable (`Console::DevLog::Filter::IsEnabled::Fn`;
//!   `Trace=all` and `Trace=short` enable every tag; short mode aliases long
//!   paths and collapses consecutive identical lines).
//! - `NowNano::Fn() -> u64`: returns the shared
//!   `Console::Telemetry::Emit::Timestamp::Fn` timestamp in nanoseconds since
//!   the Unix epoch.
//! - `EmitOTLPSpan::Fn(<Name>, <StartNano>, <EndNano>, <Attributes>)`: emits a
//!   span through `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with tier
//!   `"grove"` in debug builds only.
//! - `otel_span!(<Name>, <Start>, <Attributes>)` and `otel_span!(<Name>,
//!   <Start>)`: convenience wrappers that end the span at `NowNano::Fn()`.
//! - `MUST` print nothing when `Trace` is unset or does not enable `<Tag>`
//!   (mechanism: `Console::DevLog::Filter::IsEnabled::Fn` guard).
//!
//! ## Limits
//!
//! - `EmitOTLPSpan::Fn` returns immediately in release builds
//!   (`cfg!(debug_assertions)`).
//! - Does not configure tracing or export spans itself; it delegates to
//!   `Console::DevLog::Write::Fn::Fn` and
//!   `Console::Telemetry::Emit::Traces::Span_Gated::Fn`.

pub mod DevLogMacro;

pub mod EmitOTLPSpan;

pub mod NowNano;

pub mod OTelSpanMacro;
