use crate::{folder_head_pair::folder_head_pair, head_unpack_refusal::head_unpack_refusal, in_cone::in_cone,
    io_refusal::io_refusal, store::Store, write_file::write_file};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{EntryFacts, FsEntryKind, GitError, TreeEntryKind};

impl Store {
    pub(crate) fn sparse_write(
        &mut self, files: &dyn FileSystem, folder: &Path, cone: Vec<String>,
    ) -> Result<(), GitError> {
        self.folder_mut(folder)?.sparse = Some(cone.clone());
        let state = self.folder(folder)?;
        let tree = match (folder_head_pair(&state.head, &self.refs), &state.index) {
            ((Some(_), None), _) => return Ok(()),
            (_, Some(index)) => index.clone(),
            ((None, None), None) => return Err(head_unpack_refusal()),
            ((_, Some(commit)), None) => {
                let tree = self.commit_info(&commit)?.tree.clone();
                self.folder_mut(folder)?.index = Some(tree.clone());
                tree
            }
        };
        for (name, (kind, id)) in self.entries(&tree)? {
            let path = folder.join(&name);
            let local = local_bytes(files, &path).map_err(io_refusal(&path))?;
            match (in_cone(Some(&cone), &name), local) {
                (true, None) => write_file(files, &path, kind, self.blob_bytes(&id)?)?,
                (false, Some((is_link, bytes)))
                    if is_link == (kind == TreeEntryKind::Link) && bytes == self.blob_bytes(&id)? =>
                {
                    remove_clean(files, folder, &path)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn local_bytes(files: &dyn FileSystem, path: &Path) -> std::io::Result<Option<(bool, Vec<u8>)>> {
    match files.entry(path)? {
        Some(EntryFacts { kind: FsEntryKind::Link, target, .. }) => {
            Ok(target.map(|path| (true, path.into_os_string().into_encoded_bytes())))
        }
        _ => Ok(files.read(path)?.map(|bytes| (false, bytes))),
    }
}

fn remove_clean(files: &dyn FileSystem, folder: &Path, path: &Path) -> Result<(), GitError> {
    files.remove_file(path).map_err(io_refusal(path))?;
    for dir in path.ancestors().skip(1) {
        if dir == folder || !files.list(dir).map_err(io_refusal(dir))?.is_some_and(|names| names.is_empty()) {
            break;
        }
        files.remove_tree(dir).map_err(io_refusal(dir))?;
    }
    Ok(())
}
