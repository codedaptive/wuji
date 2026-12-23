use super::{op_records, read_ref, Fixture};
use snapshot::SnapshotOutcome;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{OpPhase, OpResult, Oid, RefMove};

pub fn assert_snapshot_written(f: &Fixture, saved: &SnapshotOutcome, head: &Oid) {
    assert!(saved.written);
    assert_eq!(read_ref(f, &f.refname), Some(saved.commit.clone()));
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(head.clone()));
    let info = f.git.commit_info(&saved.commit).unwrap();
    assert_eq!(info.tree, saved.tree);
    assert_eq!(info.parents, vec![head.clone()]);
    let records = op_records(f);
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].phase, OpPhase::Intent);
    assert_eq!(records[0].result, None);
    assert_eq!(records[1].phase, OpPhase::Done);
    assert_eq!(records[1].result, Some(OpResult::Moved));
    assert_eq!(records[0].op_id, records[1].op_id);
    for record in &records {
        assert_eq!(record.actor, "snapshot-caller");
        assert_eq!(record.kind, "snapshot");
        assert_eq!(record.moves, vec![RefMove { refname: f.refname.clone(), old: None, new: saved.commit.clone() }]);
    }
}
