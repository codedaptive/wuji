use crate::{covered::covered, io_refusal::io_refusal, store::Store, write_file::write_file};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{GitError, Oid};

pub(crate) fn write_tree(
    store: &Store, files: &dyn FileSystem, folder: &Path, tree: &Oid, sparse: Option<&[String]>,
) -> Result<(), GitError> {
    let mut writes = Vec::new();
    for (name, id) in store.files(tree)? {
        if covered(sparse, &name) {
            writes.push((folder.join(name), store.blob_bytes(&id)?));
        }
    }
    files.create_dir_all(folder).map_err(io_refusal(folder))?;
    for (path, bytes) in writes {
        write_file(files, &path, bytes)?;
    }
    Ok(())
}
