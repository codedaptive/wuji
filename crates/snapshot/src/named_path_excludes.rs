use crate::named_parts::named_parts;
use crate::sibling_exclude::sibling_exclude;
use crate::sibling_step::SiblingStep;
use wuji_types::Exclude;
use wuji_api::FileSystem;
use wuji_types::FsEntryKind;
use std::path::{Path, PathBuf};

const MAX_EXCLUDE_BYTES: usize = 256 * 1024;

pub(crate) fn named_path_excludes(fs: &dyn FileSystem, folder: &Path, paths: &[PathBuf]) -> Vec<Exclude> {
    let Some(named) = named_parts(paths) else {
        return Vec::new();
    };
    if paths.iter().any(|path| fs.entry(&folder.join(path)).is_ok_and(|m| m.is_some_and(|e| e.kind == FsEntryKind::Folder))) {
        return Vec::new();
    }
    let mut excludes = Vec::new();
    let mut bytes = 0;
    let mut work = vec![Vec::<String>::new()];
    while let Some(parent) = work.pop() {
        for exclude in list_folder(fs, folder, &parent, &named, &mut work) {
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
    fs: &'a dyn FileSystem,
    folder: &Path,
    parent: &'a [String],
    named: &'a [Vec<String>],
    work: &'a mut Vec<Vec<String>>,
) -> impl Iterator<Item = Exclude> + 'a {
    let dir = folder.join(parent.join("/"));
    fs.list(&dir).ok().flatten().into_iter().flatten().filter_map(move |entry| {
        let kind = fs.entry(&dir.join(&entry)).ok()??.kind;
        let mut parts = parent.to_vec();
        parts.push(entry.into_string().ok()?);
        match sibling_exclude(named, &parts, kind == FsEntryKind::Folder) {
            SiblingStep::Keep => None,
            SiblingStep::List => {
                work.push(parts);
                None
            }
            SiblingStep::Exclude(e) => Some(e),
        }
    })
}
