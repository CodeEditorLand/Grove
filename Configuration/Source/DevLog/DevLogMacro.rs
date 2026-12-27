//! # DevLog::DevLogMacro: the `dev_log!` macro
//!
//! ## Contract
//!
//! - `dev_log!(<Tag>, <Format>, ...)`: logs a formatted message through
//!   `Console::DevLog::Write::Fn::Fn` only when `<Tag>` is enabled by the
//!   `Trace` environment variable (`Console::DevLog::Filter::IsEnabled::Fn`)
//!   and only in debug builds: the body is compiled under
//!   `#[cfg(debug_assertions)]`, so a release build carries no format string,
//!   tag lookup or call for a dev-log site.
//!
//! ## Limits
//!
//! - Exported at the crate root by `#[macro_export]`; the macro prints nothing
//!   when the tag is disabled.

/// Log a tagged dev message. Only prints if the tag is enabled via
/// Trace, and only in debug builds (`#[cfg(debug_assertions)]`).
///
/// In `short` mode: aliases long paths, deduplicates consecutive identical
/// lines.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(debug_assertions)]
		{
			if Console::DevLog::Filter::IsEnabled::Fn($Tag) {
				Console::DevLog::Write::Fn::Fn($Tag, &format!($($Argument)*));
			}
		}
	}};
}
