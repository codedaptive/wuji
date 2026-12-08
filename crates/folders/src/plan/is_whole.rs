//! Whether a folder's paths make it whole: every path of the tree, no sparse checkout.

/// True when any of `paths` is exactly ".", the whole tree (SPEC-folders, "`.` is the whole tree"). Callers pass a
/// cone, or a record's work-order paths chained with its needed paths: until gitio can say whether a folder is
/// sparse, a folder is whole when its record's paths hold ".".
pub(crate) fn is_whole<'a>(paths: impl IntoIterator<Item = &'a String>) -> bool {
    paths.into_iter().any(|path| path == ".")
}
