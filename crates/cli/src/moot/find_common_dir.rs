//! find_common_dir: the repository's common git dir found from a folder by reading files, with no process (SPEC-cli
//! 01, "The MOOT-aware mode": with the mode off, no process started, no file written and no line printed); its
//! caller reads the config there to learn the switch unless CCWUJI_MOOT is 1 or 0.
//! No unit test: it reads the filesystem; common_dir_from_tests covers how the `.git` entry and `commondir` are read,
//! and the integration target crates/cli/tests/moot_runs covers it through the ccwuji binary.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use wuji_types::git_path;

use super::common_dir_from;

/// The common git dir of the repository holding `cwd`, in the form the shell's Git::common_dir gives it (canonical,
/// through gitio's git_path), so a record's `repo` is the same whichever found it. The first of `cwd` and its
/// ancestors holding a `.git` directory or file is read through common_dir_from, its git dir's `commondir` file read
/// when there is one. GIT_DIR and GIT_COMMON_DIR are not read: Git::common_dir's git call removes them too. None
/// when no ancestor holds `.git`, when the `.git` file or `commondir` cannot be read or is not a `gitdir:` path, or
/// when the common dir cannot be canonicalized.
pub fn find_common_dir(cwd: &Path) -> Option<PathBuf> {
    for top in cwd.ancestors() {
        let entry = top.join(".git");
        let dot_git = match fs::metadata(&entry) {
            Ok(meta) if meta.is_dir() => None,
            Ok(_) => Some(fs::read_to_string(&entry).ok()?),
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(_) => return None,
        };
        let common = common_dir_from(top, dot_git.as_deref(), read_commondir)?;
        return common.canonicalize().ok().map(|canonical| git_path(&canonical));
    }
    None
}

/// The text of `git_dir`'s `commondir` file; Ok(None) when it has none.
fn read_commondir(git_dir: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(git_dir.join("commondir")) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
