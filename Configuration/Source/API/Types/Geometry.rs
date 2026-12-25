//! # Types::Geometry: positions, ranges, locations and edits
//!
//! ## Contract
//!
//! - Declares the geometry children: `Location`, `Position`, `Range`,
//!   `TextEdit` and `WorkspaceEdit`.
//! - `MUST NOT` define a type in this file; each child owns its type's
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type's
//!   contract.

pub mod Location;

pub mod Position;

pub mod Range;

pub mod TextEdit;

pub mod WorkspaceEdit;
