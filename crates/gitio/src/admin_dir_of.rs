//! admin_dir_of: which admin folder under `<common>/worktrees/` names a worktree root. admin_dir_of_tests covers it.

use std::path::{Path, PathBuf};

/// The first admin folder whose `gitdir` text names `root`, else None (the main working copy, or an entry no folder
/// names). git derives each listed root from that file, less the trailing whitespace git trims and its `/.git`, so
/// the root's text is compared exactly. Absolute text is compared as written. Relative text (worktree.useRelativePaths)
/// is first joined to its admin folder and passed to `resolve`, which answers it as git resolves it
/// (realpath_forgiving), and the answer less its `/.git` is compared.
pub(crate) fn admin_dir_of(
    root: &Path,
    admin_dirs: &[(PathBuf, String)],
    resolve: impl Fn(&Path) -> PathBuf,
) -> Option<PathBuf> {
    admin_dirs.iter().find(|(dir, gitdir)| names(root, dir, gitdir.trim_end(), &resolve)).map(|(dir, _)| dir.clone())
}

/// Whether the trimmed `gitdir` text, written in admin folder `dir`, names `root`.
fn names(root: &Path, dir: &Path, gitdir: &str, resolve: impl Fn(&Path) -> PathBuf) -> bool {
    let named = if Path::new(gitdir).is_absolute() {
        gitdir.strip_suffix("/.git").map(PathBuf::from)
    } else {
        resolve(&dir.join(gitdir)).to_str().and_then(|text| text.strip_suffix("/.git")).map(PathBuf::from)
    };
    named.is_some_and(|named| named.as_os_str() == root.as_os_str())
}
