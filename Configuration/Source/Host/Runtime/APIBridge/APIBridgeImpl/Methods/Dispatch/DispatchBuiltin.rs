//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin: Dispatch one built-in method through the shared facade
//!
//! ## Contract
//!
//! - Dispatch one built-in method through the shared facade.
//! - `MUST` guard a method outside the generated `BuiltinMethods` rows through
//!   `BuiltinMethods::Contains(method)` and take the same not-dispatched error path
//!   before the behavior arms; the arms and their error paths stay exact.
//! - Router for the `DispatchBuiltin` tree: `Fn` owns the guarded entry, `Table`
//!   lists every arm row in original order, `Handler`/`Entry` are its typed row
//!   shape, and each family child holds one-arm leaves (`Fn`) in original order.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod Api;
pub mod Env;
pub mod Commands;
pub mod Extensions;
pub mod Workspace;
pub mod Window;
pub mod Languages;
pub mod Tasks;
pub mod Debug;
pub mod Scm;
pub mod Comments;
pub mod Notebooks;
pub mod Lm;
pub mod Authentication;
pub mod Tests;
pub mod Chat;
pub mod L10n;

pub mod Entry;
pub mod Fn;
pub mod Handler;
pub mod Table;
