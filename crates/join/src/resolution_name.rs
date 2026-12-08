//! resolution_name: the remembered-resolutions store's file name for a conflict's three blobs (SPEC-join WO-join-5).
//! resolution_name_tests covers a full key, each side missing, and sha1 and sha256 ids.

use gitio::Oid;

/// `<base>-<ours>-<theirs>`, each the blob id's full hex, or None when any side has no blob: a path added on both
/// sides, or deleted on one, has no key and is never remembered.
pub(crate) fn resolution_name(base: Option<&Oid>, ours: Option<&Oid>, theirs: Option<&Oid>) -> Option<String> {
    Some(format!("{}-{}-{}", base?.as_str(), ours?.as_str(), theirs?.as_str()))
}
