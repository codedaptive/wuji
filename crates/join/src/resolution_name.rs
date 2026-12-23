use wuji_types::Oid;

/// `<base>-<ours>-<theirs>`, each the blob id's full hex, or None when any side has no blob: a path added on both
/// sides, or deleted on one, has no key and is never remembered.
pub(crate) fn resolution_name(base: Option<&Oid>, ours: Option<&Oid>, theirs: Option<&Oid>) -> Option<String> {
    Some(format!("{}-{}-{}", base?.as_str(), ours?.as_str(), theirs?.as_str()))
}
