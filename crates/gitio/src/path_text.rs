//! path_text: a path as the text ccvcslib's questions take, with '/' separators on every platform: question 51's
//! Listing (listing_from_query.rs), and the paths of question 59 (git_tree_with_paths_answered.rs) and question 63
//! (git_write_blob_paths.rs). Its tests are in path_text_tests.rs.

use crate::GitError;
use std::path::{Path, MAIN_SEPARATOR};

/// The path's UTF-8 text with each OS separator written as '/': on Windows each '\\' becomes '/'; on other platforms
/// the text is unchanged, as a backslash there is an ordinary name character. Nothing else is normalised: a '.' part
/// and a trailing separator are kept (`a/./b` stays `a/./b`, `a/` stays `a/`) so ccvcslib's own path checks still
/// see them (a tree path with either is NotAsStored), which is why it rewrites the text rather than rebuilding it
/// from Path::components, which drops a '.' part after the first part and a trailing separator. A path that is not
/// UTF-8 is refused (no args, no code) naming it, since ccvcslib takes paths as `String`.
pub(crate) fn path_text(path: &Path) -> Result<String, GitError> {
    path.to_str()
        .map(|text| text.replace(MAIN_SEPARATOR, "/"))
        .ok_or_else(|| GitError::refusal(Vec::new(), format!("not a UTF-8 path: {path:?}")))
}
