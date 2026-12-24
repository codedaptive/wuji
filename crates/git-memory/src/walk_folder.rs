use crate::{covered::covered, io_refusal::io_refusal, under_folder_named::under_folder_named};
use std::{collections::BTreeMap, path::Path};
use wuji_api::FileSystem;
use wuji_types::{path_text, FsEntryKind, GitError};

pub(crate) fn walk_folder(
    files: &dyn FileSystem, folder: &Path, skip: &[String], folders: &[String],
) -> Result<BTreeMap<String, Vec<u8>>, GitError> {
    let mut entries = BTreeMap::new();
    visit(files, folder, "", skip, folders, &mut entries)?;
    Ok(entries)
}

fn visit(
    files: &dyn FileSystem, dir: &Path, prefix: &str, skip: &[String], folders: &[String],
    entries: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), GitError> {
    let Some(names) = files.list(dir).map_err(io_refusal(dir))? else { return Ok(()) };
    for name in names {
        let key = format!("{prefix}{}", path_text(Path::new(&name))?);
        if key == ".git" || covered(Some(skip), &key) {
            continue;
        }
        let path = dir.join(name);
        let Some(entry) = files.entry(&path).map_err(io_refusal(&path))? else { continue };
        match entry.kind {
            FsEntryKind::Folder => {
                let key = format!("{key}/");
                if !under_folder_named(folders, &key) {
                    visit(files, &path, &key, skip, folders, entries)?;
                }
            }
            FsEntryKind::File => {
                if let Some(bytes) = files.read(&path).map_err(io_refusal(&path))? {
                    entries.insert(key, bytes);
                }
            }
            FsEntryKind::Link | FsEntryKind::Other => {}
        }
    }
    Ok(())
}
