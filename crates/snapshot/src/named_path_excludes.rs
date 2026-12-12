use crate::named_parts::named_parts;
use crate::sibling_exclude::sibling_exclude;
use crate::sibling_step::SiblingStep;
use gitio::Exclude;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_EXCLUDE_BYTES: usize = 256 * 1024;

pub(crate) fn named_path_excludes(folder: &Path, paths: &[PathBuf]) -> Vec<Exclude> {
    let Some(named) = named_parts(paths) else {
        return Vec::new();
    };
    if paths.iter().any(|path| fs::symlink_metadata(folder.join(path)).is_ok_and(|m| m.is_dir())) {
        return Vec::new();
    }
    let mut excludes = Vec::new();
    let mut bytes = 0;
    let mut work = vec![Vec::<String>::new()];
    while let Some(parent) = work.pop() {
        for exclude in list_folder(folder, &parent, &named, &mut work) {
            let (Exclude::Folder(text) | Exclude::Path(text)) = &exclude;
            bytes += text.len() + 16;
            if bytes > MAX_EXCLUDE_BYTES {
                return Vec::new();
            }
            excludes.push(exclude);
        }
    }
    excludes
}

fn list_folder<'a>(
    folder: &Path,
    parent: &'a [String],
    named: &'a [Vec<String>],
    work: &'a mut Vec<Vec<String>>,
) -> impl Iterator<Item = Exclude> + 'a {
    let mut entries: Vec<_> = fs::read_dir(folder.join(parent.join("/")))
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    entries.sort_by_cached_key(fs::DirEntry::file_name);
    entries.into_iter().filter_map(move |entry| {
        let mut parts = parent.to_vec();
        parts.push(entry.file_name().into_string().ok()?);
        match sibling_exclude(named, &parts, entry.file_type().ok()?.is_dir()) {
            SiblingStep::Keep => None,
            SiblingStep::List => {
                work.push(parts);
                None
            }
            SiblingStep::Exclude(e) => Some(e),
        }
    })
}
