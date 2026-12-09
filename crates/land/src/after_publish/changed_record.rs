//! changed_record: the first replay record a pause's deletes no longer describe. changed_record_tests covers it.

use crate::after_publish::ZoneRecord;
use gitio::Oid;
use oplog::RefMove;

/// The first of `deletes`, in order, whose `old` is not its record's current value in `records` (None when the
/// record is gone), as (refname, expected: the delete's `old`, actual: the current value); None when every delete
/// still matches.
pub(crate) fn changed_record(
    deletes: &[RefMove],
    records: &[ZoneRecord],
) -> Option<(String, Option<Oid>, Option<Oid>)> {
    deletes.iter().find_map(|delete| {
        let actual = records.iter().find(|record| record.refname == delete.refname).map(|record| record.commit.clone());
        (actual != delete.old).then(|| (delete.refname.clone(), delete.old.clone(), actual))
    })
}
