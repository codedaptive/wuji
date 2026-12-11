//! common_dir_from: a repository's common git dir from what its `.git` entry and its git dir's `commondir` file
//! say, read as git reads them (SPEC-cli 01, "The MOOT-aware mode": the record's `repo`). Pure: find_common_dir
//! does the reading.

use std::io;
use std::path::{Path, PathBuf};

/// The common git dir of the folder `top` that holds `.git`. `dot_git` is None when `.git` is a directory, which is
/// then the git dir, or the text of the `.git` file, whose `gitdir: <path>` line (its trailing newline and carriage
/// returns dropped) names the git dir, relative to `top`. `commondir` reads the git dir's `commondir` file (Ok(None)
/// when it has none): its path, its trailing newline dropped, relative to the git dir, is the common dir; without
/// the file the git dir is. None when the `.git` file is not a `gitdir:` line, when either path is empty, or when
/// `commondir` fails. The answer is not resolved: it may hold `..` and be relative when `top` is.
pub fn common_dir_from(
    top: &Path,
    dot_git: Option<&str>,
    commondir: impl FnOnce(&Path) -> io::Result<Option<String>>,
) -> Option<PathBuf> {
    let git_dir = match dot_git {
        None => top.join(".git"),
        Some(text) => top.join(nonempty(text.strip_prefix("gitdir: ")?)?),
    };
    match commondir(&git_dir).ok()? {
        Some(text) => Some(git_dir.join(nonempty(&text)?)),
        None => Some(git_dir),
    }
}

fn nonempty(text: &str) -> Option<&str> {
    Some(text.trim_end_matches(['\n', '\r'])).filter(|path| !path.is_empty())
}
