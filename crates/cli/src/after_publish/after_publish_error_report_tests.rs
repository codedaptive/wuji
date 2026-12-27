// codechi:test rit
use std::path::PathBuf;

use wuji_types::{
    AfterPublishError, GitError, JoinError, LandError, LockError, LockRecord, Oid, OplogError, SquashError,
    WUJI_SQUASH_OF_KEY,
};

use super::after_publish_error_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue, Report};

const ORIGIN: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const TIP: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const COMMIT: &str = "9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e";
const SECOND: &str = "earlier zones and their folders may already have moved";
const ONE_PARENT_NEXT: &str =
    "rewrite the zone's commits as one-parent commits with author dates, then repeat the same command";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn report(error: &AfterPublishError) -> Report {
    after_publish_error_report(error, "stage")
}

fn git_error() -> GitError {
    GitError::refusal(vec!["replay".to_string()], "fatal: gitio text 5521")
}

fn refused(lines: &[&str], owner: &str, next: &str) -> Report {
    Report {
        verb: "after-publish".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

const HALF_DONE: &str = "nothing half-done is left";

fn failed(lines: &[&str]) -> Report {
    Report {
        verb: "after-publish".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: lines.iter().chain(std::iter::once(&SECOND)).map(ToString::to_string).collect(),
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn git_is_a_failure_in_the_clis_words() {
    let report = report(&AfterPublishError::Git(GitError {
        args: vec!["replay".into(), "--onto".into(), "abc".into()],
        code: Some(128),
        stderr: "fatal: replay text 5521\nsecond line\n".into(),
    }));
    assert_eq!(
        report,
        failed(&[
            "git failed while reading or replaying a zone: git replay --onto abc: exit code 128: fatal: replay text 5521\nsecond line",
        ])
    );
}

#[test]
fn a_squash_error_is_worded_as_the_landing_verbs_word_it() {
    let error = AfterPublishError::Squash(SquashError::RefMissing { refname: "refs/heads/zone/cli".to_string() });
    assert_eq!(
        report(&error),
        refused(
            &["refs/heads/zone/cli does not exist; nothing was written and no ref moved", SECOND],
            "the repository's branches",
            "create refs/heads/zone/cli, then repeat the same command",
        )
    );
}

#[test]
fn a_land_error_is_worded_as_the_landing_verbs_word_it_with_the_integration_branch() {
    let error = AfterPublishError::Land(LandError::NoLandingState { origin: oid(ORIGIN), integration: oid(TIP) });
    assert_eq!(
        report(&error),
        refused(
            &["integration is at e69de29bb2d1d6434b8b29ae775ad8c2e48c5391, not at origin \
               4b825dc642cb6eb9a060e54bf8d69288fbee4904, and no landing state names a landing in flight",
              SECOND],
            "refs/heads/stage",
            "find the op that moved it with ccwuji log --ref refs/heads/stage, then ccwuji restore <op id> \
             refs/heads/stage --actor <name>",
        )
    );
}

#[test]
fn a_held_op_log_lock_is_busy_saying_this_zones_move_did_not_run_then_second() {
    let holder =
        LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 };
    let error = AfterPublishError::Land(LandError::Oplog(OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder,
        removed_guards: Vec::new(),
    })));
    assert_eq!(
        report(&error),
        Report {
            verb: "after-publish".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec![
                "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since \
                 1763100000 (unix seconds); this zone's move did not run"
                    .to_string(),
                SECOND.to_string(),
            ],
            owner: Some("pid 4242 on build-7".to_string()),
            next: "repeat the same command later".to_string(),
            fields: vec![
                ("holder_pid".to_string(), OutValue::Number(4242)),
                ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
                ("since".to_string(), OutValue::Number(1_763_100_000)),
            ],
        }
    );
}

#[test]
fn a_join_git_error_is_a_failure_in_the_clis_words() {
    let report = report(&AfterPublishError::Join(JoinError::Git(GitError {
        args: vec!["replay".into(), "--onto".into(), "abc".into()],
        code: Some(128),
        stderr: "fatal: replay text 5521\nsecond line\n".into(),
    })));
    assert_eq!(
        report,
        failed(&[
            "git failed while replaying a zone onto origin: git replay --onto abc: exit code 128: fatal: replay text 5521\nsecond line",
        ])
    );
    let signing = GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key");
    let signing = after_publish_error_report(&AfterPublishError::Join(JoinError::Git(signing)), "stage");
    assert_eq!(signing.verb, "after-publish");
    assert_eq!(
        (signing.outcome.as_str(), signing.lines.first().map(String::as_str), signing.next.as_str()),
        (
            "signing-failed",
            Some(SECOND),
            "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
             \u{FDD3}"
        )
    );
}

#[test]
fn a_missing_onto_commit_is_refused_naming_it() {
    let error = AfterPublishError::Join(JoinError::OntoMissing(oid(ORIGIN)));
    assert_eq!(
        report(&error),
        refused(
            &[
                "origin's commit 4b825dc642cb6eb9a060e54bf8d69288fbee4904 does not exist here, so no zone can be \
                 replayed onto it",
                SECOND,
            ],
            "the repository's objects",
            "fetch or restore commit 4b825dc642cb6eb9a060e54bf8d69288fbee4904, then repeat the same command",
        )
    );
}

#[test]
fn a_missing_tip_is_refused_naming_the_ref() {
    let error = AfterPublishError::Join(JoinError::TipMissing("refs/heads/zone/land".to_string()));
    assert_eq!(
        report(&error),
        refused(
            &["refs/heads/zone/land does not exist, so its zone cannot be replayed", SECOND],
            "the repository's branches",
            "create refs/heads/zone/land, then repeat the same command",
        )
    );
}

#[test]
fn a_merge_commit_is_refused_to_the_zones_history() {
    let error = AfterPublishError::Join(JoinError::MergeCommit(oid(COMMIT)));
    assert_eq!(
        report(&error),
        refused(
            &["zone commit 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e is a merge, so replay cannot take it", SECOND],
            "the zone's history",
            ONE_PARENT_NEXT,
        )
    );
}

#[test]
fn a_root_commit_is_refused_to_the_zones_history() {
    let error = AfterPublishError::Join(JoinError::RootCommit(oid(COMMIT)));
    assert_eq!(
        report(&error),
        refused(
            &["zone commit 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e has no parent, so replay cannot take it", SECOND],
            "the zone's history",
            ONE_PARENT_NEXT,
        )
    );
}

#[test]
fn an_empty_author_date_is_refused_to_the_zones_history() {
    let error = AfterPublishError::Join(JoinError::EmptyAuthorDate(oid(COMMIT)));
    assert_eq!(
        report(&error),
        refused(
            &[
                "zone commit 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e has an empty author date, so replay cannot take \
                 it",
                SECOND,
            ],
            "the zone's history",
            ONE_PARENT_NEXT,
        )
    );
}

#[test]
fn a_tip_not_replayed_is_a_failure_naming_the_ref() {
    let error = AfterPublishError::Join(JoinError::TipNotReplayed("refs/heads/zone/join".to_string()));
    assert_eq!(
        report(&error),
        failed(&["git's replay gave no update for refs/heads/zone/join"])
    );
}

#[test]
fn a_pause_on_a_partners_commit_is_refused_to_the_zones_coordinator() {
    let error = AfterPublishError::Join(JoinError::PausedOffLine { paused: oid(COMMIT), tip: oid(TIP) });
    assert_eq!(
        report(&error),
        Report {
            fields: vec![(
                "fresh_replay".to_string(),
                OutValue::Object(vec![
                    ("tip".to_string(), OutValue::Text("e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".to_string())),
                    ("files".to_string(), OutValue::Null),
                    ("state".to_string(), OutValue::Null),
                ]),
            )],
            ..refused(
                &["9c1f3e2a7b6d is a partner's commit a bridge merge keeps, so its resolution is not replayed", SECOND],
                "the zone's coordinator",
                "put the files the paused replay wrote back as e69de29bb2d1 has them (remove those it lacks), \
                 remove its state file by hand, then repeat the same command",
            )
        }
    );
}

#[test]
fn an_unrelated_zone_is_refused_naming_its_tip_and_origin() {
    let error = AfterPublishError::Unrelated { zone: "land".to_string(), origin: oid(ORIGIN), tip: oid(TIP) };
    assert_eq!(
        report(&error),
        refused(
            &[
                "zone land at e69de29bb2d1d6434b8b29ae775ad8c2e48c5391 shares no history with origin \
                 4b825dc642cb6eb9a060e54bf8d69288fbee4904",
                SECOND,
            ],
            "zone land",
            "rebuild the zone branch from origin, then repeat the same command",
        )
    );
}

#[test]
fn no_squash_of_is_refused_asking_for_the_published_zone() {
    let error = AfterPublishError::NoSquashOf { zone: "cli".to_string() };
    assert_eq!(
        report(&error),
        refused(
            &[
                &format!(
                    "no squash of zone cli on origin's line carries a {WUJI_SQUASH_OF_KEY} trailer, so the squash \
                     published from it cannot be found"
                ),
                SECOND,
            ],
            "zone cli's squashes",
            "name the zone whose squash was published: ccwuji after-publish <zone> [--move <zone>]... --actor <name>",
        )
    );
}

#[test]
fn a_squash_source_the_zone_does_not_hold_is_refused_naming_the_zone_and_the_source() {
    for (zone, line, next) in [
        (
            "cli",
            "zone cli's published squash was made from 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e, which zone cli does \
             not hold, itself or as a recorded replay",
            "restore refs/heads/zone/cli to a commit that holds 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e (find it \
             with ccwuji log --ref refs/heads/zone/cli, then ccwuji restore <op id> refs/heads/zone/cli --actor \
             <name>), then repeat the same command",
        ),
        (
            "a b",
            "zone a b's published squash was made from 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e, which zone a b does \
             not hold, itself or as a recorded replay",
            "restore refs/heads/zone/a b to a commit that holds 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e (find it \
             with ccwuji log --ref 'refs/heads/zone/a b', then ccwuji restore <op id> 'refs/heads/zone/a b' --actor \
             <name>), then repeat the same command",
        ),
    ] {
        let error = AfterPublishError::SquashOfNotInZone { zone: zone.to_string(), squash_of: oid(COMMIT) };
        let mut actual = report(&error);
        actual.next = fill_next_words(&actual.next, |word| shell_word_for(word, false));
        assert_eq!(actual, refused(&[line, SECOND], &format!("zone {zone}"), next), "{zone}");
    }
}

#[test]
fn the_squash_git_arm_prints_no_gitios_text() {
    for error in [
        AfterPublishError::Squash(SquashError::Git(git_error())),
    ] {
        let printed = format!("{:?}", report(&error));
        assert!(!printed.contains("5521"), "{printed}");
    }
}

fn assert_failure_without_half_done(error: &AfterPublishError) {
    let report = report(error);
    assert_eq!(report.exit, ExitCode::Failure, "{report:?}");
    assert!(!report.lines.iter().any(|line| line == HALF_DONE), "{report:?}");
    assert!(report.lines.iter().any(|line| line == SECOND), "{report:?}");
}

#[test]
fn a_git_failure_keeps_second_and_never_says_nothing_half_done() {
    assert_failure_without_half_done(&AfterPublishError::Git(git_error()));
}

#[test]
fn a_join_git_failure_keeps_second_and_never_says_nothing_half_done() {
    assert_failure_without_half_done(&AfterPublishError::Join(JoinError::Git(git_error())));
}

#[test]
fn a_tip_not_replayed_keeps_second_and_never_says_nothing_half_done() {
    assert_failure_without_half_done(&AfterPublishError::Join(JoinError::TipNotReplayed(
        "refs/heads/zone/join".to_string(),
    )));
}

#[test]
fn a_squash_git_failure_keeps_second_and_never_says_nothing_half_done() {
    assert_failure_without_half_done(&AfterPublishError::Squash(SquashError::Git(git_error())));
}

#[test]
fn a_land_git_failure_keeps_second_and_never_says_nothing_half_done() {
    assert_failure_without_half_done(&AfterPublishError::Land(LandError::Git(git_error())));
}
