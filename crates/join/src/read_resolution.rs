//! read_resolution: reads one remembered-resolutions store entry. No unit test: it reads real files;
//! decode_resolution_tests covers the text, and the integration tests in tests/resolution/remembered.rs cover it.

use crate::decode_resolution::decode_resolution;
use crate::resolution_path::resolution_path;
use gitio::Oid;
use std::path::Path;

/// The resolved blob recorded under `name`, or None. A store entry that does not read, missing or unreadable or
/// not in the layout encode_resolution writes, is unknown, never an error (SPEC-join WO-join-5).
pub(crate) fn read_resolution(common_dir: &Path, name: &str) -> Option<Oid> {
    decode_resolution(&std::fs::read_to_string(resolution_path(common_dir, name)).ok()?)
}
