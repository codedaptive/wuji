use std::path::Path;

use wuji_api::FolderRecords;
use wuji_types::{CheckoutRecord, FolderError, FolderRecord, Oid, RecordedBase};

use super::read_checkout_record::read_checkout_record;
use super::read_recorded_base::read_recorded_base;
use super::rewrite_checkout_base::rewrite_checkout_base;
use super::rewrite_request_base::rewrite_request_base;
use super::FolderRecordsStandIn;

impl FolderRecords for FolderRecordsStandIn {
    fn read_checkout_record(&self, git_dir: &Path) -> Result<Option<CheckoutRecord>, FolderError> {
        read_checkout_record(self, git_dir)
    }

    fn read_recorded_base(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
        read_recorded_base(self, git_dir)
    }

    fn rewrite_checkout_base(&self, folder: &Path, base: &Oid) -> Result<CheckoutRecord, FolderError> {
        rewrite_checkout_base(self, folder, base)
    }

    fn rewrite_request_base(&self, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError> {
        rewrite_request_base(self, folder, base)
    }
}
