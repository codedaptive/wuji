//! realpath_forgiving: a path resolved the way git resolves a path that may not exist yet. It reads the disk, so it
//! is owed no unit test: tests/typed/realpath_forgiving.rs covers it.

use crate::git_path;
use std::path::{Component, Path, PathBuf};

/// `path` as git's strbuf_realpath_forgiving answers it, for comparing a path with one git printed: the longest
/// prefix that exists is canonicalized (symlinks and `..` resolved there), and the components past it, which do not
/// exist, are appended unchanged. The answer is in the form git accepts (git_path); on Windows its text has a
/// forward slash for each backslash, as git prints paths (a path that is not valid UTF-8 keeps its backslashes). A
/// path no prefix of which can be canonicalized comes back as given, except that on Windows its backslashes become
/// forward slashes too (same exception). It never fails.
pub fn realpath_forgiving(path: &Path) -> PathBuf {
    let components: Vec<Component> = path.components().collect();
    let resolved = (1..=components.len()).rev().find_map(|existing| {
        let canonical = components[..existing].iter().collect::<PathBuf>().canonicalize().ok()?;
        Some(components[existing..].iter().fold(git_path(&canonical), |out, rest| out.join(rest)))
    });
    with_forward_slashes(resolved.unwrap_or_else(|| path.to_path_buf()))
}

/// On Windows a UTF-8 path with each `\` replaced by `/`; every other path, and every path elsewhere, as given.
fn with_forward_slashes(path: PathBuf) -> PathBuf {
    match path.to_str().filter(|_| cfg!(windows)) {
        Some(text) => PathBuf::from(text.replace('\\', "/")),
        None => path,
    }
}
