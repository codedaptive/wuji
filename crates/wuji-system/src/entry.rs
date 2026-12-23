use crate::{build_output::is_link, optional::optional};
use std::fs;
use std::io;
use std::path::Path;
use wuji_types::{EntryFacts, FsEntryKind};

pub(crate) fn entry(path: &Path) -> io::Result<Option<EntryFacts>> {
    let Some(meta) = optional(fs::symlink_metadata(path))? else {
        return Ok(None);
    };
    let (kind, target) = match meta.file_type() {
        _ if is_link(&meta) => (FsEntryKind::Link, Some(fs::read_link(path)?)),
        ty if ty.is_dir() => (FsEntryKind::Folder, None),
        ty if ty.is_file() => (FsEntryKind::File, None),
        _ => (FsEntryKind::Other, None),
    };
    Ok(Some(EntryFacts { kind, len: meta.len(), target }))
}
