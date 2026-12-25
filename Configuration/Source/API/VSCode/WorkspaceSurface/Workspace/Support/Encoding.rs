//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding: local codecs
//!
//! ## Contract
//!
//! - Declares `Encoding_Name`, `EncodeLocally`, `DecodeLocally`,
//!   `ParseEncodedBytes`, `UTF16Bytes`, `UTF16Units`, `HexDecode` and
//!   `HexEncode`.
//! - `MUST NOT` define a function in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its codec.

pub mod DecodeLocally;

pub mod EncodeLocally;

pub mod Encoding_Name;

pub mod HexDecode;

pub mod HexEncode;

pub mod ParseEncodedBytes;

pub mod UTF16Bytes;

pub mod UTF16Units;
