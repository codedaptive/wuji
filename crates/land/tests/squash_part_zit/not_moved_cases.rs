// codechi:test zit
use crate::fixture::{fix, made, oid, without, Fixture, SQUASH_REF, ZONE_REF};
use land::{SquashAnswer, SquashPartAnswer};

#[test]
fn without_last_squashes_the_prefix_and_repeat_is_same() {
    let fx = Fixture::new();
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    let held = fx.commit(&first, "held", "held\n", "held");
    fx.set_ref(ZONE_REF, &held);
    let part = without(&["held"]);
    let squash = made(fx.part(&part));
    assert_eq!(squash.source, oid(&first));
    assert_eq!(squash.requests, vec!["one"]);
    assert_eq!(fx.files(&squash.commit.to_string()), vec!["base", "one"]);
    assert_eq!(fx.ref_of(ZONE_REF), held);
    assert_eq!(fx.ref_of(SQUASH_REF), squash.commit.to_string());
    let log = fx.oplog();
    assert!(log.is_some());
    assert_eq!(fx.part(&part), SquashPartAnswer::Squashed(SquashAnswer::Same(squash)));
    assert_eq!(fx.oplog(), log);
    assert_eq!(fx.ref_of(ZONE_REF), held);
}

#[test]
fn fix_joined_last_keeps_the_change_id_without_moving_the_zone() {
    let fx = Fixture::new();
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    fx.set_ref(ZONE_REF, &first);
    let prior = fx.squash();
    let last = fx.commit(&first, "fix", "fix\n", "fix");
    fx.set_ref(ZONE_REF, &last);
    let squash = made(fx.part(&fix("fix")));
    assert_eq!(squash.source, oid(&last));
    assert_eq!(squash.requests, vec!["one", "fix"]);
    assert_eq!(squash.change_id, prior.change_id);
    assert_eq!(fx.ref_of(ZONE_REF), last);
}

#[test]
fn without_accepts_a_published_squash_and_draws_a_new_change_id() {
    let fx = Fixture::new();
    let first = fx.commit(&fx.base, "one", "one\n", "one");
    fx.set_ref(ZONE_REF, &first);
    let prior = fx.squash();
    fx.set_ref("refs/heads/main", &prior.commit.to_string());
    // The zone stands on the published squash, as after_publish_settling puts it on origin.
    let next = fx.commit(&prior.commit.to_string(), "next", "next\n", "next");
    let held = fx.commit(&next, "held", "held\n", "held");
    fx.set_ref(ZONE_REF, &held);
    let squash = made(fx.part(&without(&["held"])));
    assert_ne!(squash.change_id, prior.change_id);
    assert_eq!(squash.source, oid(&next));
    assert_eq!(squash.requests, vec!["next"]);
    assert_eq!(fx.ref_of(ZONE_REF), held);
}
