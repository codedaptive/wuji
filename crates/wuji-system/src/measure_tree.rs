use crate::{link_len::link_len, optional::optional};
use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use wuji_types::{measure_entry, measure_entry_error, FsEntryKind, TreeSize};

pub(crate) fn measure_tree(path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
    let mut size = TreeSize { bytes: 0, newest: None };
    let Some(root) = optional(fs::symlink_metadata(path)).map_err(|error| measure_entry_error(path, error))? else {
        return Ok(size);
    };
    if kind_of(&root) != FsEntryKind::Folder {
        return count(size, path, &root);
    }
    let mut stack: Vec<(PathBuf, Option<Metadata>)> = vec![(path.to_path_buf(), None)];
    while let Some((dir, own)) = stack.pop() {
        let Some(entries) = optional(fs::read_dir(&dir)).map_err(|error| measure_entry_error(&dir, error))? else {
            continue;
        };
        if let Some(meta) = &own {
            size = count(size, &dir, meta)?;
        }
        for entry in entries {
            let entry = entry.map_err(|error| measure_entry_error(&dir, error))?;
            if own.is_none() && skip.iter().any(|name| entry.file_name() == **name) {
                continue;
            }
            let child = entry.path();
            let Some(meta) = optional(fs::symlink_metadata(&child)).map_err(|error| measure_entry_error(&child, error))? else {
                continue;
            };
            if kind_of(&meta) == FsEntryKind::Folder {
                stack.push((child, Some(meta)));
            } else {
                size = count(size, &child, &meta)?;
            }
        }
    }
    Ok(size)
}

fn kind_of(meta: &Metadata) -> FsEntryKind {
    match meta.file_type() {
        ty if ty.is_symlink() => FsEntryKind::Link,
        ty if ty.is_dir() => FsEntryKind::Folder,
        ty if ty.is_file() => FsEntryKind::File,
        _ => FsEntryKind::Other,
    }
}

fn count(size: TreeSize, path: &Path, meta: &Metadata) -> io::Result<TreeSize> {
    let kind = kind_of(meta);
    let len = match kind {
        FsEntryKind::Folder => 0,
        FsEntryKind::Link => match optional(fs::read_link(path)).map_err(|error| measure_entry_error(path, error))? {
            Some(target) => link_len(&target),
            None => return Ok(size),
        },
        FsEntryKind::File | FsEntryKind::Other => meta.len(),
    };
    let mtime = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs());
    Ok(measure_entry(size, kind, len, mtime))
}
