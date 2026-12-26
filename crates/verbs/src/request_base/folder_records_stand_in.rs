use std::cell::RefCell;
use std::path::Path;

use wuji_api::FolderRecords;
use wuji_types::{CheckoutRecord, FolderError, FolderKind, FolderRecord, GitError, Oid, RecordError, RecordedBase};

use super::StoredRecord;

pub struct FolderRecordsStandIn {
    pub stored: RefCell<StoredRecord>,
    pub rewrite_failure: Option<GitError>,
}

impl FolderRecords for FolderRecordsStandIn {
    fn read_checkout_record(&self, git_dir: &Path) -> Result<Option<CheckoutRecord>, FolderError> {
        match &*self.stored.borrow() {
            StoredRecord::Checkout(record) => Ok(Some(record.clone())),
            StoredRecord::Missing | StoredRecord::Folder(..) => Ok(None),
            StoredRecord::Unreadable(error) => Err(unreadable(git_dir, error)),
        }
    }

    fn read_recorded_base(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
        match &*self.stored.borrow() {
            StoredRecord::Folder(record, partners) => {
                Ok(Some(RecordedBase { base: record.base.clone(), partners: partners.clone() }))
            }
            StoredRecord::Missing | StoredRecord::Checkout(_) => Ok(None),
            StoredRecord::Unreadable(error) => Err(unreadable(git_dir, error)),
        }
    }

    fn rewrite_checkout_base(&self, folder: &Path, base: &Oid) -> Result<CheckoutRecord, FolderError> {
        if let Some(error) = &self.rewrite_failure {
            return Err(FolderError::Git(error.clone()));
        }
        match &mut *self.stored.borrow_mut() {
            StoredRecord::Checkout(record) => {
                record.base = base.clone();
                Ok(record.clone())
            }
            StoredRecord::Folder(record, _) => {
                Err(FolderError::DifferentFolder { path: folder.to_path_buf(), existing: record.clone() })
            }
            StoredRecord::Missing => Err(FolderError::NotAFolder {
                path: folder.to_path_buf(),
                reason: "a worktree with no Wuji checkout record".into(),
            }),
            StoredRecord::Unreadable(error) => Err(unreadable(folder, error)),
        }
    }

    fn rewrite_request_base(&self, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError> {
        if let Some(error) = &self.rewrite_failure {
            return Err(FolderError::Git(error.clone()));
        }
        match &mut *self.stored.borrow_mut() {
            StoredRecord::Folder(record, partners) => match record.kind {
                FolderKind::Request => {
                    record.base = base.base.clone();
                    *partners = base.partners.clone();
                    Ok(record.clone())
                }
                FolderKind::Zone => {
                    Err(FolderError::ZoneFolder { path: folder.to_path_buf(), zone: record.zone.clone() })
                }
                FolderKind::Attempt(k) => Err(FolderError::AttemptFolder { path: folder.to_path_buf(), k }),
            },
            StoredRecord::Checkout(_) => Err(FolderError::CheckoutFolder { path: folder.to_path_buf() }),
            StoredRecord::Missing => Err(FolderError::NotAFolder {
                path: folder.to_path_buf(),
                reason: "a worktree with no Wuji folder record".into(),
            }),
            StoredRecord::Unreadable(error) => Err(unreadable(folder, error)),
        }
    }
}

fn unreadable(path: &Path, error: &RecordError) -> FolderError {
    FolderError::Record { path: path.to_path_buf(), error: error.clone() }
}
