//! # VSCode::ProviderStore: the live provider registrations
//!
//! ## What this is
//!
//! Tracks every language-provider registration with the handle that retires it,
//! so a disposal can find exactly the one it was given.
//!
//! ## What it refuses
//!
//! - A lost registration: each provider is stored with its handle, so a
//!   `Disposable` always has something to remove rather than silently doing
//!   nothing.

use std::sync::{
	Arc,
	atomic::{AtomicU32, Ordering},
};

use bbtree::BBTreeMap;

use crate::dev_log;
use super::{
	Disposable::Disposable,
	DocumentSelector::Type as DocumentSelector,
};

/// Tracks all active language provider registrations with their handles.
///
/// A registration is added when an extension calls `register_*_provider` and
/// removed when `Disposable::dispose()` is called on the returned handle.
#[derive(Debug, Default)]
pub struct ProviderStore {
	/// Map from handle → (provider_type, selector) for diagnostics. The key
	/// is `u64` because a thread-shared `BBTreeMap` needs a key with an
	/// inline key (only 64- and 128-bit integers have one).
	pub entries:BBTreeMap<u64, (String, String)>,

	/// Monotonically increasing handle counter.
	pub next_handle:AtomicU32,
}

impl ProviderStore {
	/// Returns the next unique handle and inserts a registration record.
	pub fn insert(&self, provider_type:&str, selector:&str) -> u32 {
		let Handle = self.next_handle.fetch_add(1, Ordering::Relaxed);

		let _ = self.entries.insert(
			u64::from(Handle),
			(provider_type.to_string(), selector.to_string()),
		);

		Handle
	}

	/// Removes a registration by handle (called from Disposable::dispose).
	pub fn remove(&self, handle:u32) {
		self.entries.remove(&u64::from(handle));
	}

	/// Returns the number of active registrations.
	pub fn len(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.entries.scan::<u64, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}
