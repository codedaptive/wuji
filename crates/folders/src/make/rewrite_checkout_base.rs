use std::path::Path;

use wuji_api::{FileSystem, GitRepo};
use wuji_types::{CheckoutRecord, FolderError, Oid};

use super::{not_a_folder, read_checkout_read, read_folder_record, write_checkout_record};
use crate::record::CheckoutRead;

pub fn rewrite_checkout_base<G: GitRepo + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    base: &Oid,
) -> Result<CheckoutRecord, FolderError> {
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let Some(CheckoutRead { record: existing, volume }) = read_checkout_read(fs, &git_dir)? else {
        return Err(match read_folder_record(fs, &git_dir)? {
            Some(existing) => FolderError::DifferentFolder { path: folder.to_path_buf(), existing },
            None => not_a_folder(folder, "a worktree with no Wuji checkout record"),
        });
    };
    let read = CheckoutRead { record: CheckoutRecord { base: base.clone(), ..existing }, volume };
    write_checkout_record(fs, &git_dir, &read)?;
    Ok(read.record)
}
