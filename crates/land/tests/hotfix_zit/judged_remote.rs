// codechi:test rit
use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR};
use crate::plain_git::{commit, plain, set_identity, tree};
use crate::require_none::REQUIRE_NONE;
use gitio::{Git, Oid};
use land::{publish_hotfix_recorded, CheckedPublish, EvidenceRule, HotfixJudged, HotfixOutcome};
use oplog::{open_intents, read_op_log};

fn unpushed(fx: &Fixture) -> (Oid, Oid) {
    let origin = commit(&fx.git, &tree(&fx.git, &[("a.txt", "base\n"), ("local.txt", "local\n")]),
        std::slice::from_ref(&fx.base), "unpushed\n");
    fx.set_ref("refs/heads/main", &origin);
    fx.set_ref("refs/heads/integration", &origin);
    let hotfix = commit(&fx.git, &tree(&fx.git, &[("a.txt", "base\n"), ("local.txt", "local\n"), ("hotfix.txt", "fix\n")]),
        std::slice::from_ref(&origin), "hotfix\n");
    record(&fx.git, "hotfix-proof", &hotfix);
    (origin, hotfix)
}

fn no_open_push(fx: &Fixture) {
    let records = read_op_log(&fx.common).unwrap().records;
    assert!(open_intents(&records).iter().all(|r| r.kind != "publish-push"));
}

fn behind_or_absent(absent: bool) {
    let fx = Fixture::new();
    let (origin, hotfix) = unpushed(&fx);
    if absent { plain(&fx.remote.repo, &["update-ref", "-d", "refs/heads/main"], &[]); }
    let found = if absent { None } else { Some(fx.base.clone()) };
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &hotfix).unwrap(),
        HotfixJudged::RemoteBehind { found: found.clone(), expected: origin.clone() });
    assert_eq!(fx.branch("main"), origin);
    assert_eq!(fx.branch("integration"), origin);
    assert_eq!(fx.remote.read_ref("refs/heads/main").unwrap(), found);
    no_open_push(&fx);
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, true, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &hotfix).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: true, pushed: true })));
    assert_eq!(fx.remote_main(), hotfix);
    assert_eq!(fx.branch("main"), hotfix);
    assert_eq!(fx.branch("integration"), hotfix);
    assert_eq!(fx.remote.commit_info(&hotfix).unwrap().parents, vec![origin.clone()]);
    assert_eq!(fx.remote.commit_info(&origin).unwrap().parents, vec![fx.base.clone()]);
    no_open_push(&fx);
}

fn diverged(catch_up: bool) {
    let fx = Fixture::new();
    let (origin, hotfix) = unpushed(&fx);
    let found = commit(&fx.git, &tree(&fx.git, &[("a.txt", "base\n"), ("other.txt", "other\n")]),
        std::slice::from_ref(&fx.base), "other\n");
    plain(&fx.repo.path, &["push", "origin", &format!("{found}:refs/heads/main")], &[]);
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, catch_up, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &hotfix).unwrap(),
        HotfixJudged::RemoteDiverged { found: found.clone(), expected: origin.clone() });
    assert_eq!(fx.branch("main"), origin);
    assert_eq!(fx.branch("integration"), origin);
    assert_eq!(fx.remote_main(), found);
    no_open_push(&fx);
}

#[test]
fn a_remote_diverged_while_the_hotfix_push_was_refused() {
    let fx = Fixture::new();
    let (origin, hotfix) = unpushed(&fx);
    plain(&fx.repo.path, &["push", "origin", &format!("{origin}:refs/heads/main")], &[]);
    let moved = fx.someone_else_pushes_on(&fx.base, &[("a.txt", "base\n"), ("other.txt", "other\n")], "other");
    // The moved commit is already in the remote; leave the push quarantine before updating its ref.
    fx.install_pre_receive(&format!(
        "#!/bin/sh\nset -e\nunset GIT_QUARANTINE_PATH GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES\n\
         git update-ref refs/heads/main {moved} {origin}\nexit 1\n"
    ));
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &hotfix).unwrap(),
        HotfixJudged::RemoteDiverged { found: moved.clone(), expected: origin.clone() });
    assert_eq!(fx.branch("main"), origin);
    assert_eq!(fx.branch("integration"), origin);
    assert_eq!(fx.remote_main(), moved);
    no_open_push(&fx);
}

macro_rules! cases {
    ($($name:ident: $case:ident($value:expr)),+ $(,)?) => {$(
        #[test]
        fn $name() { $case($value); }
    )+};
}
cases!(behind_then_catch_up: behind_or_absent(false), absent_then_catch_up: behind_or_absent(true),
    diverged_without_catch_up: diverged(false), diverged_with_catch_up: diverged(true));

#[test]
fn evidenced_remote_ahead_is_origin_moved() {
    let fx = Fixture::new();
    let squash = fx.landed();
    let state = fx.landing();
    let hotfix = fx.hotfix();
    record(&fx.git, "hotfix-proof", &hotfix);
    let clone = fx.elsewhere.path.join("other");
    plain(&fx.elsewhere.path, &["clone", "--quiet", fx.remote.repo.to_str().unwrap(), clone.to_str().unwrap()], &[]);
    set_identity(&clone);
    plain(&clone, &["config", "user.name", "Other"], &[]);
    plain(&clone, &["config", "user.email", "other@example.invalid"], &[]);
    let other = Git::new(&clone);
    let found = commit(&other, &tree(&other, &[("a.txt", "base\n"), ("other.txt", "other\n")]),
        std::slice::from_ref(&fx.base), "other\n");
    let evidence = record(&other, "hotfix-proof", &found);
    let evidence_ref = format!("refs/wuji/evidence/{found}/hotfix-proof");
    plain(&clone, &["push", "--atomic", "origin", &format!("{found}:refs/heads/main"), &format!("{evidence_ref}:{evidence_ref}")], &[]);
    let rule = EvidenceRule { land: vec![], publish: vec!["publish-proof".into()] };
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&rule), Some(&hotfix_rule()), &hotfix).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::OriginMoved { found: found.clone() })));
    assert_eq!(fx.branch("main"), found);
    assert_eq!(fx.remote_main(), found);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing(), state);
    assert_eq!(fx.git.read_ref(&evidence_ref).unwrap(), Some(evidence));
    no_open_push(&fx);
}

#[cfg(unix)]
#[test]
fn hotfix_push_landed_close_failed() {
    use crate::push_close_lock::during_push;
    use land::PublishRecordedError;
    let fx = Fixture::new();
    let hotfix = fx.hotfix();
    record(&fx.git, "hotfix-proof", &hotfix);
    let answer = during_push(&fx.repo.path, &fx.common, false, || {
        publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &hotfix)
    });
    let records = read_op_log(&fx.common).unwrap().records;
    let open: Vec<_> = open_intents(&records).into_iter().filter(|r| r.kind == "publish-push").collect();
    assert_eq!(open.len(), 1);
    match answer {
        Err(PublishRecordedError::PushNotRecorded { op_id, pushed }) => {
            assert_eq!(op_id, open[0].op_id);
            assert!(pushed);
        }
        other => panic!("expected PushNotRecorded: {other:?}"),
    }
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.branch("integration"), fx.base);
    assert_eq!(fx.remote_main(), hotfix);
}
