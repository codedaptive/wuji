use std::path::Path;

use wuji_types::{FolderError, FolderKind, FolderRecord, RecordedBase};

use super::unreadable::unreadable;
use super::FolderRecordsStandIn;
use crate::request_base::StoredRecord;

pub(super) fn rewrite_request_base(
    records: &FolderRecordsStandIn,
    folder: &Path,
    base: &RecordedBase,
) -> Result<FolderRecord, FolderError> {
    for partner in &base.partners {
        wuji_types::zone_branch(&partner.zone).map_err(FolderError::Plan)?;
        if let Some(request) = &partner.request {
            wuji_types::request_branch(&partner.zone, request).map_err(FolderError::Plan)?;
        }
    }
    if let Some(error) = &records.rewrite_failure {
        return Err(FolderError::Git(error.clone()));
    }
    match &mut *records.stored.borrow_mut() {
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
