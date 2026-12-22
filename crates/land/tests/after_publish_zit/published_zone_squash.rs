// codechi:test zit

use crate::fixture::{
    hotfix_on_main, land_and_publish, made, record_ref, refs, request_squash_and_publish, run,
    three_published_squashes, Fixture, PUBLISHED, PUBLISHED_FILES,
};
use crate::plain_git::{commit, tree};
use land::{published_zone_squash, AfterPublishError, SquashError};

#[test]
fn published_zone_returns_the_trailer_carrying_squash() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published work");
    let squash = made(&fx, PUBLISHED);
    let origin = land_and_publish(&fx, &squash);
    assert_eq!(origin, squash.commit);
    assert_eq!(published_zone_squash(&fx.git, &refs(), PUBLISHED).unwrap(), Some(squash.commit));
}

#[test]
fn hotfix_only_origin_has_no_published_zone_squash() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published work");
    hotfix_on_main(&fx);
    assert_eq!(published_zone_squash(&fx.git, &refs(), PUBLISHED).unwrap(), None);
}

#[test]
fn request_squash_on_origin_has_no_published_zone_squash() {
    let fx = Fixture::new();
    request_squash_and_publish(&fx);
    assert_eq!(published_zone_squash(&fx.git, &refs(), PUBLISHED).unwrap(), None);
}

#[test]
fn missing_zone_branch_has_no_published_squash() {
    let fx = Fixture::new();
    assert_eq!(published_zone_squash(&fx.git, &refs(), "missing").unwrap(), None);
}

#[test]
fn unrelated_zone_branch_has_no_published_squash() {
    let fx = Fixture::new();
    let a1 = fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published work");
    let squash = made(&fx, PUBLISHED);
    let origin = land_and_publish(&fx, &squash);
    let unrelated = commit(&fx.git, &tree(&fx.git, &PUBLISHED_FILES), &[], "unrelated\n");
    fx.set_ref("refs/heads/zone/land", &unrelated);
    fx.set_ref(&record_ref(PUBLISHED, &a1), &unrelated);
    assert_eq!(fx.git.merge_base(&origin, &unrelated).unwrap(), None);
    assert_eq!(published_zone_squash(&fx.git, &refs(), PUBLISHED).unwrap(), None);
}

#[test]
fn squash_two_back_is_found_when_its_source_is_held_by_replay() {
    let fx = Fixture::new();
    let history = three_published_squashes(&fx);
    fx.set_ref(&record_ref(PUBLISHED, &history.a1), &history.tip);
    assert_eq!(published_zone_squash(&fx.git, &refs(), PUBLISHED).unwrap(), Some(history.origin1));
}

#[test]
fn three_published_squashes_are_absent_when_no_source_is_held() {
    let fx = Fixture::new();
    three_published_squashes(&fx);
    assert_eq!(published_zone_squash(&fx.git, &refs(), PUBLISHED).unwrap(), None);
}

#[test]
fn oldest_squash_is_found_when_two_sources_are_held_by_replay() {
    let fx = Fixture::new();
    let history = three_published_squashes(&fx);
    assert_ne!(history.origin1, history.origin2);
    fx.set_ref(&record_ref(PUBLISHED, &history.a1), &history.tip);
    fx.set_ref(&record_ref(PUBLISHED, &history.a2), &history.tip);
    assert_eq!(published_zone_squash(&fx.git, &refs(), PUBLISHED).unwrap(), Some(history.origin1));
}

#[test]
fn missing_origin_branch_is_refused() {
    let fx = Fixture::new();
    fx.join_onto(PUBLISHED, &fx.base, &PUBLISHED_FILES, "published work");
    run(&fx.git, &["update-ref", "-d", "refs/heads/main"]);
    assert!(matches!(
        published_zone_squash(&fx.git, &refs(), PUBLISHED),
        Err(AfterPublishError::Squash(SquashError::RefMissing { refname })) if refname == "refs/heads/main"
    ));
}
