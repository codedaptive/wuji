//! path_text: gitio's public form of a path for git and ccvcslib, as UTF-8 text with '/' separators on every
//! platform. In gitio it gives the paths of listing_from_query.rs, git_tree_with_paths_answered.rs and
//! git_write_blob_paths.rs. Its tests are in path_text_tests.rs.

use crate::GitError;
use std::path::{Path, MAIN_SEPARATOR};

/// Returns the path's UTF-8 text with, on Windows, each MAIN_SEPARATOR ('\\') written as '/'; on other platforms the
/// text is unchanged, as a backslash there is an ordinary name character. Nothing else is normalised: '.' parts and
/// trailing separators are kept (`a/./b` stays `a/./b`, `a/` stays `a/`) so ccvcslib's own path checks still see
/// them. That is why it rewrites the text rather than rebuilding it from Path::components, which drops a '.' part
/// after the first part and a trailing separator. A path that is not UTF-8 is refused with `GitError::refusal` (no
/// args, no code) whose message is `not a UTF-8 path: <path:?>`, since ccvcslib takes paths as `String`.
pub fn path_text(path: &Path) -> Result<String, GitError> {
    path.to_str()
        .map(|text| text.replace(MAIN_SEPARATOR, "/"))
        .ok_or_else(|| GitError::refusal(Vec::new(), format!("not a UTF-8 path: {path:?}")))
}
