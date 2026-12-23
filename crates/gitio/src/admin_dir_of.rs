use std::path::{Path, PathBuf};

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
