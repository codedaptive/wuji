use crate::FoldersOps;
use std::path::Path;
use wuji_types::{CheckoutRecord, FolderError, FolderRecord, Oid, RecordedBase};

pub trait FolderRecords {
    fn read_checkout_record(&self, git_dir: &Path) -> Result<Option<CheckoutRecord>, FolderError>;
    fn read_recorded_base(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError>;
    fn rewrite_checkout_base(&self, folder: &Path, base: &Oid) -> Result<CheckoutRecord, FolderError>;
    fn rewrite_request_base(&self, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError>;
}

impl<T: FoldersOps + ?Sized> FolderRecords for T {
    fn read_checkout_record(&self, git_dir: &Path) -> Result<Option<CheckoutRecord>, FolderError> {
        FoldersOps::read_checkout_record(self, git_dir)
    }

    fn read_recorded_base(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
        FoldersOps::read_recorded_base(self, git_dir)
    }

    fn rewrite_checkout_base(&self, folder: &Path, base: &Oid) -> Result<CheckoutRecord, FolderError> {
        FoldersOps::rewrite_checkout_base(self, folder, base)
    }

    fn rewrite_request_base(&self, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError> {
        FoldersOps::rewrite_request_base(self, folder, base)
    }
}
