//! # VSCode::ProviderStore: the live provider registrations
//!
//! ## Contract
//!
//! - `insert(<ProviderType>, <Selector>) -> u32`: allocates the next handle and
//!   stores `(provider_type, selector, "")` under it.
//! - `insert_with_trigger(<ProviderType>, <Selector>, <Trigger>) -> u32`: the
//!   same with a comma-joined trigger-character list.
//! - `remove(<Handle>)`: removes the entry for the handle; a missing handle is
//!   a no-op.
//! - `len() -> usize`: counts the stored registrations by scanning the map.
//! - `MUST` return a distinct handle per insert until the `u32` counter wraps
//!   (mechanism: `AtomicU32::fetch_add`).
//!
//! ## Limits
//!
//! - Does not reclaim or reuse handles and does not detect counter wrap; a
//!   wrapped handle can collide with an existing entry and the insert error is
//!   ignored.
//! - A `remove` for a handle that was never inserted silently does nothing.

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

	/// Map from handle to `(provider_type, selector, trigger_characters)`. The
	/// key is `u64` because a thread-shared `BBTreeMap` needs an inline key
	/// (only 64- and 128-bit integers have one).
	pub entries:BBTreeMap<u64, (String, String, String)>,

	/// Monotonically increasing handle counter.
	pub next_handle:AtomicU32,
}

impl ProviderStore {

	/// Allocates the next handle and inserts a registration record with no
	/// trigger characters.
	pub fn insert(&self, provider_type:&str, selector:&str) -> u32 {
		self.insert_with_trigger(provider_type, selector, "")
	}

	/// Allocates the next handle and inserts a registration record with a
	/// comma-joined trigger-character list.
	pub fn insert_with_trigger(
		&self,

		provider_type:&str,

		selector:&str,

		trigger_characters:&str,
	) -> u32 {
		let Handle = self.next_handle.fetch_add(1, Ordering::Relaxed);

		let _ = self.entries.insert(
			u64::from(Handle),

			(
				provider_type.to_string(),

				selector.to_string(),

				trigger_characters.to_string(),
			),
		);

		Handle
	}

	/// Removes a registration by handle; a missing handle is a no-op.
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
