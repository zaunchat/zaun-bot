//! Publisher keys. Not built yet: signing must use the exact composite construction of the
//! Zaun specification §3.3 (RFC 10073 `id-MLDSA65-Ed25519-SHA512`), which lives in
//! `zaun-community-protocol`. `zbot` will link that crate rather than re-implement it.

use std::path::Path;

const NOT_YET: &str = "not yet implemented: needs zaun-community-protocol composite signing \
                       (use `zbot pack --unsigned` and a host with allow_unsigned = true for now)";

/// `zbot keygen`.
pub fn keygen(_out: &Path) -> Result<(), String> {
    Err(NOT_YET.to_owned())
}

/// `zbot sign`.
pub fn sign(_package: &Path, _key: &Path) -> Result<(), String> {
    Err(NOT_YET.to_owned())
}
