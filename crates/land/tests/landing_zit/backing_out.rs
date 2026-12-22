// codechi:test rit
//! Backing out: back_out after a merge landing restores integration, and a second back_out has nothing to back out.

use crate::fixture::{refs, Fixture, ACTOR, ID_A, ORIGIN_FILES, SQUASH_FILES};
use crate::plain_git::{commit, tree};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use join::Receipts;
use land::{back_out, land_batch_checked_settling, BackOutAnswer, BatchLandAnswer};
use std::path::Path;
use oplog::{read_op_log, ChangeId, OpPhase, RefMove};

#[test]
fn back_out_restores_integration_then_has_nothing_to_back_out() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let origin = fx.move_origin(&ORIGIN_FILES);
    let BatchLandAnswer::Landed { integration: merge } = land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap() else {
        panic!("a clean merge landing must answer Landed");
    };
    assert_eq!(
        back_out(&fx.git, &refs(), ACTOR).unwrap(),
        BackOutAnswer::BackedOut { change_id: ChangeId::parse("klmnopqrstuvwxyzklmnopqrstuvwxyz").unwrap() }
    );
    assert_eq!(fx.branch("integration"), origin);
    assert_eq!(fx.branch("main"), origin);
    assert_eq!(fx.landing_json(), None);
    assert_eq!(fx.git.commit_info(&squash.commit).unwrap().parents, vec![fx.base.clone()]);
    let records = read_op_log(&fx.common).unwrap().records;
    let last = records.last().unwrap();
    assert_eq!((last.kind.as_str(), last.phase), ("land-back-out", OpPhase::Done));
    assert_eq!(
        last.moves,
        vec![RefMove { refname: "refs/heads/integration".to_string(), old: Some(merge), new: origin.clone() }]
    );
    assert_eq!(back_out(&fx.git, &refs(), ACTOR).unwrap(), BackOutAnswer::NothingToBackOut);
    assert_eq!(fx.branch("integration"), origin);
}

macro_rules! backing_out_after_origin_moves {
    ($name:ident, $descends_from_base:expr) => {
        #[test]
        fn $name() {
            let fx = Fixture::new();
            let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
            let BatchLandAnswer::Landed { integration: landed } = land_batch_checked_settling(
                &fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false),
            ).map(require_evidence_done).unwrap() else {
                panic!("a clean landing must answer Landed");
            };
            let parents = if $descends_from_base { std::slice::from_ref(&fx.base) } else { &[] };
            let origin = commit(&fx.git, &tree(&fx.git, &ORIGIN_FILES), parents, "hotfix\n");
            fx.set_branch("main", &origin);
            let expected = if $descends_from_base { &origin } else { &fx.base };

            assert_eq!(
                back_out(&fx.git, &refs(), ACTOR).unwrap(),
                BackOutAnswer::BackedOut { change_id: ChangeId::parse(ID_A).unwrap() }
            );
            assert_eq!(fx.branch("integration"), *expected);
            assert_eq!(fx.branch("main"), origin);
            assert_eq!(fx.landing_json(), None);
            let records = read_op_log(&fx.common).unwrap().records;
            let last = records.last().unwrap();
            assert_eq!((last.kind.as_str(), last.phase), ("land-back-out", OpPhase::Done));
            assert_eq!(
                last.moves,
                vec![RefMove {
                    refname: "refs/heads/integration".to_string(),
                    old: Some(landed),
                    new: expected.clone(),
                }]
            );
        }
    };
}

backing_out_after_origin_moves!(back_out_onto_hotfix_descending_from_base, true);
backing_out_after_origin_moves!(back_out_onto_base_when_origin_diverges, false);
