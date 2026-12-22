// codechi:test rit
use crate::fixture::{refs, Fixture, ACTOR, ID_A};
use crate::plain_git::plain;
use crate::require_none::REQUIRE_NONE;
use join::Receipts;
use land::{land_batch_checked_settling, BatchLandAnswer, EvidenceChecked};
use std::path::{Path, PathBuf};

#[test]
fn landing_settles_receipts_to_integration() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &[("a.txt", "base\n"), ("receipts.lock", "squash\n")], ID_A);
    let integration = fx.move_origin(&[("a.txt", "base\n"), ("receipts.lock", "integration\n")]);
    assert_eq!(land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).unwrap().answer,
        EvidenceChecked::Done(BatchLandAnswer::Conflicted { files: vec![PathBuf::from("receipts.lock")] }));
    assert_eq!(fx.branch("integration"), integration);
    let matcher = |p: &Path| p == Path::new("receipts.lock");
    let result =
        land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&matcher))
            .unwrap();
    assert_eq!(result.settled, vec![PathBuf::from("receipts.lock")]);
    let EvidenceChecked::Done(BatchLandAnswer::Landed { integration: landed }) = result.answer else {
        panic!("expected a landing: {:?}", result.answer);
    };
    assert_eq!(fx.branch("integration"), landed);
    assert_eq!(plain(&fx.repo.path, &["show", &format!("{landed}:receipts.lock")], &[]), b"integration\n");
}
