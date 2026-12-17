// codechi:test zit
use crate::fixture::*;
use land::{withdraw_request, BatchLandAnswer, WithdrawAnswer, WithdrawError};

#[test]
fn withdraw_deletes_request_squash_ref() {
    let fx = Fixture::new();
    let request = fx.commit(&fx.base, &[("base", "base\n"), ("docs", "docs\n")], "docs work", REQUEST);
    fx.set_ref(REQUEST_REF, &request);
    let squashed = fx.made();
    assert_eq!(withdraw_request(&fx.git, &refs(), ZONE, REQUEST, ACTOR).unwrap(),
        WithdrawAnswer::Withdrawn { commit: squashed.commit, change_id: Some(squashed.change_id) });
    assert_eq!(fx.get(REQUEST_SQUASH_REF), None);
    assert_eq!(fx.get(REQUEST_REF), Some(request));
    assert_eq!(fx.get(ZONE_REF), Some(fx.base.clone()));
}

#[test]
fn withdraw_refuses_a_landing_request_squash() {
    let fx = Fixture::new();
    let request = fx.commit(&fx.base, &[("base", "base\n"), ("docs", "docs\n")], "docs work", REQUEST);
    fx.set_ref(REQUEST_REF, &request);
    let squashed = fx.made();
    assert_eq!(fx.land(&squashed), BatchLandAnswer::Landed { integration: squashed.commit.clone() });
    let refs_before = fx.snapshot();
    let log = fx.log();
    match withdraw_request(&fx.git, &refs(), ZONE, REQUEST, ACTOR) {
        Err(WithdrawError::Landing { zone, commit, change_id }) => {
            assert_eq!(zone, ZONE);
            assert_eq!(commit, squashed.commit);
            assert_eq!(change_id, squashed.change_id);
        }
        other => panic!("expected Landing: {other:?}"),
    }
    assert_eq!(fx.snapshot(), refs_before);
    assert_eq!(fx.log(), log);
}
