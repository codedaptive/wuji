// codechi:test zut
use crate::seeded::{caller, line, movement, record};
use crate::support::StandIns;
use oplog::{encode_marked_record, restore_in, undo_in};
use wuji_api::GitRefs;
use wuji_types::{Oid, OpPhase, OplogError};

const EVIDENCE: &str = "refs/wuji/evidence/proof";
const OTHER: &str = "refs/wuji/a";

#[test]
fn undo_refuses_an_op_that_created_an_evidence_ref_whatever_its_kind() {
    for kind in ["evidence-record", "evidence-fetched", "join"] {
        for (before, after) in [(false, true), (true, false), (true, true)] {
            let f = StandIns::new();
            seed(&f, kind, before, after);
            let log = f.memory.log_bytes();
            let refs = f.git.list_refs("refs/wuji/").unwrap();
            assert!(matches!(undo_in(&f.git, f.memory.store(), &[OTHER.into()], &caller("undo"), &[]),
                Err(OplogError::EvidenceRecord { refname }) if refname == EVIDENCE), "{kind} {before} {after}");
            assert_eq!(f.memory.log_bytes(), log);
            assert_eq!(f.git.list_refs("refs/wuji/").unwrap(), refs);
        }
    }
}

#[test]
fn restore_refuses_to_delete_an_evidence_ref_created_after_the_checkpoint() {
    for (before, after) in [(false, true), (true, false), (true, true)] {
        let f = StandIns::new();
        seed(&f, "join", before, after);
        let log = f.memory.log_bytes();
        let refs = f.git.list_refs("refs/wuji/").unwrap();
        let result = restore_in(&f.git, f.memory.store(), "checkpoint", &[OTHER.into(), EVIDENCE.into()], &caller("restore"), &[]);
        assert!(matches!(result, Err(OplogError::EvidenceRecord { refname }) if refname == EVIDENCE), "{before} {after}");
        assert_eq!(f.memory.log_bytes(), log);
        assert_eq!(f.git.list_refs("refs/wuji/").unwrap(), refs);
    }
}

fn seed(f: &StandIns, kind: &str, before: bool, after: bool) {
    let old = f.commit(&[], "before");
    let new = f.commit(&[], "after");
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    f.set_ref(OTHER, &new);
    if after {
        f.set_ref(EVIDENCE, &new);
    }
    let moves = [movement(OTHER, None, &new), movement(EVIDENCE, before.then_some(&old), if after { &new } else { &zero })];
    let log = line("checkpoint", OpPhase::Done, &[])
        + &encode_marked_record(&record("later", kind, OpPhase::Done, &moves), &[], None) + "\n";
    f.memory.set_log_bytes(log.as_bytes());
}
