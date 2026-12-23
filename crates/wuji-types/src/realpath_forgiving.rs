use crate::git_path;
use std::io;
use std::path::{Component, Path, PathBuf};

pub fn realpath_forgiving(path: &Path, canonicalize: impl Fn(&Path) -> io::Result<PathBuf>) -> PathBuf {
    let components: Vec<Component> = path.components().collect();
    let resolved = (1..=components.len()).rev().find_map(|existing| {
        let prefix = components[..existing].iter().collect::<PathBuf>();
        let canonical = canonicalize(&prefix).ok()?;
        Some(components[existing..].iter().fold(git_path(&canonical), |out, rest| out.join(rest)))
    });
    with_forward_slashes(resolved.unwrap_or_else(|| path.to_path_buf()))
}

fn with_forward_slashes(path: PathBuf) -> PathBuf {
    match path.to_str().filter(|_| cfg!(windows)) {
        Some(text) => PathBuf::from(text.replace('\\', "/")),
        None => path,
    }
}
