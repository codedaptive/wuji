use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::FsEntryKind;

use super::{walk_up, RootAnswer};

pub(crate) fn read_root_answer(fs: &dyn FileSystem, root: &Path) -> RootAnswer {
    match fs.entry(root) {
        Ok(Some(entry)) if entry.kind == FsEntryKind::Folder => RootAnswer::Folder,
        Ok(Some(_)) => RootAnswer::NotFolder,
        Ok(None) => RootAnswer::NotFound(walk_up(fs, root)),
        Err(e) => RootAnswer::Failed(e.to_string()),
    }
}
