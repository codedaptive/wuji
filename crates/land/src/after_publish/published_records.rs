use crate::after_publish::{replay_record_ref, ZoneRecord};
use wuji_types::{GitError, Oid, RefMove};

pub(crate) fn published_records(zone: &str, source: &Oid, records: &[ZoneRecord]) -> Result<Vec<RefMove>, GitError> {
    let own = replay_record_ref(zone, source.as_str());
    records
        .iter()
        .filter(|r| r.behind || r.refname == own)
        .map(|r| {
            Ok(RefMove {
                refname: r.refname.clone(),
                old: Some(r.commit.clone()),
                new: Oid::parse(&"0".repeat(r.commit.as_str().len()))?,
            })
        })
        .collect()
}
