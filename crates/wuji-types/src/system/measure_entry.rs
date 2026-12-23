use super::{FsEntryKind, TreeSize};

pub fn measure_entry(size: TreeSize, kind: FsEntryKind, len: u64, mtime: Option<u64>) -> TreeSize {
    let bytes = match kind {
        FsEntryKind::Folder => size.bytes,
        FsEntryKind::File | FsEntryKind::Link | FsEntryKind::Other => size.bytes.saturating_add(len),
    };
    TreeSize { bytes, newest: size.newest.max(mtime) }
}
