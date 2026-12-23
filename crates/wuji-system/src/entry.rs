use crate::{link_len::link_len, optional::optional};
use std::fs;
use std::io;
use std::path::Path;
use wuji_types::{EntryFacts, FsEntryKind};

pub(crate) fn entry(path: &Path) -> io::Result<Option<EntryFacts>> {
    let Some(meta) = optional(fs::symlink_metadata(path))? else {
        return Ok(None);
    };
    let (kind, target) = match meta.file_type() {
        ty if ty.is_symlink() => (FsEntryKind::Link, Some(fs::read_link(path)?)),
        ty if ty.is_dir() => (FsEntryKind::Folder, None),
        ty if ty.is_file() => (FsEntryKind::File, None),
        _ => (FsEntryKind::Other, None),
    };
    let len = target.as_deref().map_or(meta.len(), link_len);
    Ok(Some(EntryFacts { kind, len, target }))
}
