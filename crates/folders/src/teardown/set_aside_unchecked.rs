use std::path::Path;

use wuji_api::{FileSystem, GitFolder};

use super::{set_aside_file, set_aside_path, write_set_aside_record, SetAsideRecord, Teardown};
use wuji_types::{FolderError, SetAside};
use crate::make::{partly_removed, remove_locked_worktree};

pub(crate) fn set_aside_unchecked<G: GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    common: &Path,
    op_id: &str,
    key: &str,
    teardown: &Teardown,
) -> Result<Option<SetAside>, FolderError> {
    let in_place = || remove_locked_worktree(git, fs, &teardown.path, &teardown.admin_dir).map(|()| None);
    let (None, Some(name)) = (&teardown.gone, &teardown.set_aside) else {
        return in_place();
    };
    let pins = git.nested_pins(&teardown.path).map_err(FolderError::Git)?;
    if !pins.is_empty() || modules_present(fs, &teardown.admin_dir) {
        return in_place();
    }
    let set_aside = set_aside_path(&teardown.path, name);
    let record = SetAsideRecord {
        op_id: op_id.to_string(),
        key: key.to_string(),
        folder: teardown.path.clone(),
        set_aside: set_aside.clone(),
    };
    if !write_set_aside_record(fs, common, name, &record)? {
        return in_place();
    }
    let file = set_aside_file(common, name);
    if fs.rename(&teardown.path, &set_aside).is_err() {
        let _ = fs.remove_file(&file);
        return in_place();
    }
    if let Err(refusal) = in_place() {
        return Err(put_back(fs, &teardown.path, &set_aside, &file, refusal));
    }
    Ok(Some(SetAside { path: set_aside, file }))
}

fn modules_present(fs: &dyn FileSystem, admin_dir: &Path) -> bool {
    let mut path = admin_dir.join("modules");
    for _ in 0..=40 {
        let Ok(Some(entry)) = fs.entry(&path) else {
            return false;
        };
        if entry.kind != wuji_types::FsEntryKind::Link {
            return true;
        }
        let Some(target) = entry.target else {
            return false;
        };
        path.set_file_name(target);
    }
    false
}

fn put_back(fs: &dyn FileSystem, path: &Path, set_aside: &Path, file: &Path, refusal: FolderError) -> FolderError {
    let back = fs.rename(set_aside, path);
    let _ = fs.remove_file(file);
    match (back, refusal) {
        (Ok(()), FolderError::PartlyRemoved { .. }) => partly_removed(fs, path),
        (Ok(()), refusal) => refusal,
        (Err(_), FolderError::PartlyRemoved { .. }) => partly_removed(fs, set_aside),
        (Err(source), _) => FolderError::Io {
            path: set_aside.to_path_buf(),
            source,
        },
    }
}
