//! short_id: a commit id as the absorb reports print it. short_id_tests covers it.

use wuji_types::Oid;

/// The first 12 hex digits of `id`: gitio's Oid has no short form of its own. absorb_report and absorb_join_refusal
/// both print commits this way.
pub(super) fn short_id(id: &Oid) -> &str {
    let full = id.as_str();
    &full[..full.len().min(12)]
}
