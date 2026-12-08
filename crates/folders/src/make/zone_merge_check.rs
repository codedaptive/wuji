//! zone_merge_check: whether set_zone_merge may write a merge into a folder's record.
//! zone_merge_check_tests covers it.

use std::path::Path;

use super::FolderError;
use crate::plan::{check_partner, PlanError};
use crate::record::{FolderKind, FolderRecord, RecordedBase};

/// Refuses any record but a zone folder's as DifferentFolder at `folder`, carrying `existing`. With a `merge`,
/// refuses as Plan a merge with no partners, a partner that names a request (a zone folder's merge holds zones
/// only), and a partner whose zone name check_partner refuses. No merge (removing the key) passes on a zone record.
pub(crate) fn zone_merge_check(
    folder: &Path,
    existing: &FolderRecord,
    merge: Option<&RecordedBase>,
) -> Result<(), FolderError> {
    if existing.kind != FolderKind::Zone {
        return Err(FolderError::DifferentFolder {
            path: folder.to_path_buf(),
            existing: existing.clone(),
        });
    }
    let Some(merge) = merge else {
        return Ok(());
    };
    if merge.partners.is_empty() {
        return Err(plan("a zone folder's merge names no partner: it needs at least one".to_string()));
    }
    for partner in &merge.partners {
        if let Some(request) = &partner.request {
            return Err(plan(format!(
                "a zone folder's merge holds zones only, and partner {}/{} is a request",
                partner.zone, request
            )));
        }
        check_partner(partner).map_err(FolderError::Plan)?;
    }
    Ok(())
}

fn plan(reason: String) -> FolderError {
    FolderError::Plan(PlanError { reason })
}
