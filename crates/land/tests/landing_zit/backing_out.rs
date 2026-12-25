// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, ID_A, ORIGIN_FILES, SQUASH_FILES};
use join_memory::JoinMemory;
use land::{back_out, BackOutAnswer};
use oplog_memory::LogMemory;
use wuji_api::LogOps;
use wuji_types::{BatchLandAnswer, ChangeId, OpPhase, RefMove};

#[test]
fn back_out_restores_integration_then_has_nothing_to_back_out() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let join = JoinMemory::new(&fx.git);
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let origin = fx.move_origin(&ORIGIN_FILES);
    let BatchLandAnswer::Landed { integration: merge } = fx.land(&log, &join, &squash).unwrap() else { panic!("expected landing") };
    assert_eq!(back_out(&fx.git, &log, &fx.fs, &refs(), ACTOR).unwrap(), BackOutAnswer::BackedOut { change_id: ChangeId::parse(ID_A).unwrap() });
    assert_eq!(fx.branch("integration"), origin);
    assert_eq!(fx.branch("main"), origin);
    assert_eq!(fx.landing_json(), None);
    let records = log.read_op_log().unwrap().records;
    let last = records.last().unwrap();
    assert_eq!((last.kind.as_str(), last.phase), ("land-back-out", OpPhase::Done));
    assert_eq!(last.moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(merge), new: origin.clone() }]);
    assert_eq!(back_out(&fx.git, &log, &fx.fs, &refs(), ACTOR).unwrap(), BackOutAnswer::NothingToBackOut);
    assert_eq!(fx.branch("integration"), origin);
}

macro_rules! backing_out_after_origin_moves {
    ($name:ident, $descends:expr) => {
    #[test]
    fn $name() {
        let descends = $descends;
        let fx = Fixture::new();
        let log = LogMemory::new(&fx.git);
        let join = JoinMemory::new(&fx.git);
        let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
        let BatchLandAnswer::Landed { integration: landed } = fx.land(&log, &join, &squash).unwrap() else { panic!("expected landing") };
        let parents = if descends { std::slice::from_ref(&fx.base) } else { &[] };
        let origin = fx.commit(&ORIGIN_FILES, parents, "hotfix\n");
        fx.set_branch("main", &origin);
        let expected = if descends { &origin } else { &fx.base };
        assert_eq!(back_out(&fx.git, &log, &fx.fs, &refs(), ACTOR).unwrap(), BackOutAnswer::BackedOut { change_id: ChangeId::parse(ID_A).unwrap() });
        assert_eq!(&fx.branch("integration"), expected);
        assert_eq!(fx.branch("main"), origin);
        assert_eq!(fx.landing_json(), None);
        let records = log.read_op_log().unwrap().records;
        let last = records.last().unwrap();
        assert_eq!((last.kind.as_str(), last.phase), ("land-back-out", OpPhase::Done));
        assert_eq!(last.moves, vec![RefMove { refname: "refs/heads/integration".into(), old: Some(landed), new: expected.clone() }]);
    }
    };
}

backing_out_after_origin_moves!(back_out_onto_hotfix_descending_from_base, true);
backing_out_after_origin_moves!(back_out_onto_base_when_origin_diverges, false);
