use crate::covered::covered;
use std::{collections::BTreeMap, io, path::Path};
use wuji_api::FileSystem;
use wuji_types::{path_text, FsEntryKind, GitError};

pub(crate) fn walk_folder(
    files: &dyn FileSystem, folder: &Path, skip: &[String],
) -> Result<BTreeMap<String, Vec<u8>>, GitError> {
    let mut entries = BTreeMap::new();
    visit(files, folder, "", skip, &mut entries)?;
    Ok(entries)
}

fn visit(
    files: &dyn FileSystem, dir: &Path, prefix: &str, skip: &[String], entries: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), GitError> {
    let Some(names) = files.list(dir).map_err(failure(dir))? else { return Ok(()) };
    for name in names {
        let key = format!("{prefix}{}", path_text(Path::new(&name))?);
        if key == ".git" || covered(Some(skip), &key) {
            continue;
        }
        let path = dir.join(name);
        let Some(entry) = files.entry(&path).map_err(failure(&path))? else { continue };
        match entry.kind {
            FsEntryKind::Folder => visit(files, &path, &format!("{key}/"), skip, entries)?,
            FsEntryKind::File => {
                if let Some(bytes) = files.read(&path).map_err(failure(&path))? {
                    entries.insert(key, bytes);
                }
            }
            FsEntryKind::Link | FsEntryKind::Other => {}
        }
    }
    Ok(())
}

fn failure(path: &Path) -> impl FnOnce(io::Error) -> GitError + '_ {
    |error| GitError::refusal(vec![], format!("{}: {error}", path.display()))
}
