//! # VSCode::Contract::Registration: one registration in a VSCode API namespace
//!
//! ## Contract
//!
//! - `Register::Fn(Store, Transport, Kind, ID, Label, Register_Method,
//!   Dispose_Method, Namespace, Registered, Disposed) -> Disposable`: inserts a
//!   registration under `Kind`, logs `<Namespace> <Registered>`, forwards
//!   `Register_Method` with `{extension_id, handle, id, label}` when a
//!   transport is wired, and returns a `Disposable` that removes it, logs
//!   `<Namespace> <Disposed>` and forwards `Dispose_Method` with
//!   `{extension_id, handle}`.
//! - `Register_Type::Fn(Store, Transport, Kind, Type, Register_Method,
//!   Dispose_Method, Namespace, Registered, Disposed) -> Disposable`: the same
//!   for a type-only registration, forwarding `{extension_id, handle, type}`
//!   and logging `type=<Type>`.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//! - Serialization failures for forwarded notifications are discarded.
//!
//! ## Limits
//!
//! - Sends only the selector strings, never the registered object.
//! - Does not track state; the caller's `ProviderStore` owns the registrations.
//!
//! Because: the VSCode namespaces repeated the same insert, notify and dispose
//! body; one owner keeps the forwarding and disposal in step.

pub mod Register;

pub mod Register_Inner;

pub mod Register_Type;

pub mod Send;
