// codechi:test rit
use super::publish_world::{dated_commit, publish, World, INTEGRATION, MAIN, SQUASH_REF};
use super::support::{require_publish_done, REQUIRE_NONE};
use crate::support::raw;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{OpPhase, PublishAnswer, PublishJudged, PublishOutcome, RefMove};

fn catch_up(count: usize, absent: bool) {
    let fx = World::new();
    let tree = fx.git.commit_info(&fx.base).unwrap().tree;
    let mut history = vec![fx.base.clone()];
    for n in 0..count {
        let commit = dated_commit(&fx.git, &tree, history.last(), &format!("unpushed {n}\n"), "2000-01-15T00:00:00+00:00");
        history.push(commit);
    }
    let expected = history.last().unwrap();
    for branch in [MAIN, INTEGRATION] { raw(&fx.git, &["update-ref", branch, expected.as_str()]); }
    let squash = fx.land(expected);
    let (found, lease) = if absent {
        raw(&fx.remote, &["update-ref", "-d", MAIN]);
        (None, "absent")
    } else {
        (Some(fx.base.clone()), fx.base.as_str())
    };
    assert_eq!(publish(&fx.git, None, false, &REQUIRE_NONE).unwrap(),
        PublishJudged::RemoteBehind { found: found.clone(), expected: expected.clone() });
    assert_eq!(fx.remote.read_ref(MAIN).unwrap(), found);
    assert_eq!(&fx.git.read_ref(MAIN).unwrap().unwrap(), expected);
    assert_eq!(fx.git.read_ref(INTEGRATION).unwrap().unwrap(), squash);
    fx.assert_state(&squash, expected, &squash);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap().unwrap(), squash);
    assert!(fx.pushes().is_empty());

    let outcome = require_publish_done(publish(&fx.git, None, true, &REQUIRE_NONE).unwrap());
    assert_eq!(outcome, PublishOutcome { answer: PublishAnswer::Published { origin: squash.clone() }, pushed: true });
    assert_eq!(fx.remote.read_ref(MAIN).unwrap().unwrap(), squash);
    assert_eq!(fx.git.read_ref(MAIN).unwrap().unwrap(), squash);
    assert!(!fx.common.join("wuji/landing.json").try_exists().unwrap());
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None);
    history.push(squash.clone());
    for pair in history.windows(2) {
        assert_eq!(fx.remote.commit_info(&pair[1]).unwrap().parents, vec![pair[0].clone()]);
    }
    let pushes = fx.pushes();
    let [intent, done] = pushes.as_slice() else { panic!("{pushes:?}") };
    assert_eq!(intent.record.phase, OpPhase::Intent);
    assert_eq!(done.record.phase, OpPhase::Done);
    assert_eq!(intent.record.op_id, done.record.op_id);
    assert_eq!(intent.record.key, format!("publish-push:origin:refs/heads/main:{lease}:{squash}"));
    assert_eq!(intent.record.moves, vec![RefMove { refname: MAIN.into(), old: found, new: squash }]);
}

macro_rules! catch_up_cases {
    ($($name:ident: $count:literal, $absent:literal;)+) => {$(
        #[test]
        fn $name() { catch_up($count, $absent); }
    )+};
}
catch_up_cases! {
    behind_three_commits: 3, false;
    behind_two_weeks_and_thirty_commits: 30, false;
    absent_remote_branch_is_created_only_with_catch_up: 3, true;
}
