//! # VSCode::CommandSurface::CommandNamespace::Contract::Command: command handle
//!
//! ## Contract
//!
//! - `ContractCommandRow`: the unique command identifier.
//!
//! ## Limits
//!
//! - Handle only; carries no callback.

/// Command representation
#[derive(Debug, Clone)]
pub struct ContractCommandRow {

	/// The unique identifier of the command
	pub id:String,
}
