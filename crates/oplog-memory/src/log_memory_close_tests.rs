// codechi:test zut
use crate::{intent::intent, test_git::test_git, test_op::test_op, LogMemory};
use wuji_api::LogOps;
use wuji_types::{OpPhase, OpResult};

#[test]
fn close() {
    for (row, result, phase) in [
        ("moved", OpResult::Moved, OpPhase::Done),
        ("not_moved", OpResult::NotMoved { refs: vec![] }, OpPhase::Failed),
        ("stale", OpResult::Stale { refname: "refs/heads/topic".into(), actual: None }, OpPhase::Failed),
        ("step_refused", OpResult::StepRefused { why: "refused".into() }, OpPhase::Failed),
    ] {
        let git = test_git();
        let log = LogMemory::new(&git);
        log.set_unix_now(321);
        let values = vec![("a".into(), "b".into())];
        let record = log.close(intent(&test_op(&git), &values), result.clone());
        assert_eq!(record.phase, phase, "{row}");
        assert_eq!(record.result, Some(result), "{row}");
        assert_eq!(record.at, 321, "{row}");
        let entries = log.read_valued_log().unwrap().records;
        let last = entries.last().unwrap();
        assert_eq!(last.record, record, "{row}");
        assert_eq!(last.values, values, "{row}");
    }
}
