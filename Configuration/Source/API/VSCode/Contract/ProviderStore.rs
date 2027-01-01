//! # VSCode::Contract::ProviderStore: the live provider registrations
//!
//! ## Contract
//!
//! - `Struct::insert(<ProviderType>, <Selector>) -> u32`: allocates the next
//!   handle and stores `(provider_type, selector, "")` under it.
//! - `Struct::insert_with_trigger(<ProviderType>, <Selector>, <Trigger>) ->
//!   u32`: the same with a comma-joined trigger-character list.
//! - `Struct::remove(<Handle>)`: removes the entry for the handle; a missing
//!   handle is a no-op.
//! - `Struct::len() -> usize`: counts the stored registrations by scanning the
//!   map.
//! - `MUST` return a handle that is not currently active: a counter wrap skips
//!   handles that are still registered instead of overwriting their records
//!   (mechanism: `AtomicU32::fetch_add` + `update_or_insert`).
//!
//! ## Limits
//!
//! - Does not reclaim or reuse handles; only after the `u32` counter wraps may
//!   a freed handle be allocated again. An allocator failure cannot be reported
//!   through the `u32` return and leaves the map unchanged.
//! - A `remove` for a handle that was never inserted silently does nothing.

pub mod Insert;

pub mod InsertWithTrigger;

pub mod Len;

pub mod Remove;

#[cfg(test)]
mod Test;

/// Tracks all active language provider registrations with their handles.
///
/// A registration is added when an extension calls `register_*_provider` and
/// removed when `Disposable::dispose()` is called on the returned handle.
#[derive(Debug, Default)]
pub struct ContractProviderStore {
	/// Map from handle to `(provider_type, selector, trigger_characters)`. The
	/// key is `u64` because a thread-shared `BBTreeMap` needs an inline key
	/// (only 64- and 128-bit integers have one).
	pub entries: BBTreeMap<u64, (String, String, String)>,

	/// Monotonically increasing handle counter.
	pub next_handle: AtomicU32,
}

use std::sync::atomic::AtomicU32;

use bbtree::BBTreeMap;
