use crate::after_publish::{replay_record_ref, ZoneRecord};
use wuji_types::{MappedCommit, RefMove};

pub(crate) fn replay_records(zone: &str, mapped: &[MappedCommit], records: &[ZoneRecord]) -> Vec<RefMove> {
    let written: Vec<String> = mapped.iter().map(|m| replay_record_ref(zone, m.source.as_str())).collect();
    let writes = mapped.iter().zip(&written).map(|(m, refname)| RefMove {
        refname: refname.clone(),
        old: records.iter().find(|r| &r.refname == refname).map(|r| r.commit.clone()),
        new: m.replayed.clone(),
    });
    let carries = records.iter().filter(|r| !written.contains(&r.refname)).filter_map(|r| {
        let m = mapped.iter().find(|m| m.source == r.commit)?;
        Some(RefMove { refname: r.refname.clone(), old: Some(r.commit.clone()), new: m.replayed.clone() })
    });
    writes.chain(carries).filter(|m| m.old.as_ref() != Some(&m.new)).collect()
}
