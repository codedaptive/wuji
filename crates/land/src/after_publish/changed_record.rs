use crate::after_publish::ZoneRecord;
use wuji_types::{Oid, RefMove};

pub(crate) fn changed_record(
    deletes: &[RefMove],
    records: &[ZoneRecord],
) -> Option<(String, Option<Oid>, Option<Oid>)> {
    deletes.iter().find_map(|delete| {
        let actual = records.iter().find(|record| record.refname == delete.refname).map(|record| record.commit.clone());
        (actual != delete.old).then(|| (delete.refname.clone(), delete.old.clone(), actual))
    })
}
