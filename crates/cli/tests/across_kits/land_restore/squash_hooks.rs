// codechi:test rit
use super::squash_world::{made, oid, one_commit_zone, Fixture, SQUASH_REF, ZONE};
use land::{HookedCommitSquashError, SquashAnswer};
use wuji_types::{HookedCommitRefusal, WUJI_CHANGE_ID_KEY, WUJI_ZONE_KEY};

fn assert_hook_refuses(hook: &str, script: &str, code: i32, output: Option<&str>) {
    let (fx, _) = one_commit_zone();
    fx.install_hook(hook, script);
    let before = fx.observe();

    let Err(HookedCommitSquashError::Refused(refusal)) = fx.squash(ZONE, Some("Fix the guard")) else {
        panic!("{hook} must refuse the squash");
    };
    assert_eq!(refusal.hook, hook, "{hook}");
    assert_eq!(refusal.code, code, "{hook}");
    if let Some(output) = output {
        assert_eq!(refusal.output, output, "{hook}");
    }
    assert_eq!(fx.ref_of(SQUASH_REF), None, "{hook}");
    assert_eq!(fx.observe(), before, "{hook}");
}

#[test]
fn a_refusing_hook_stops_the_squash_and_moves_nothing() {
    for (hook, script, code) in [
        ("pre-commit", "#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 7\n", 7),
        ("commit-msg", "#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 9\n", 9),
    ] {
        assert_hook_refuses(hook, script, code, Some("hook output\nhook error\n"));
    }
}

#[cfg(unix)]
#[test]
fn a_killed_hook_stops_the_squash_and_moves_nothing() {
    assert_hook_refuses("pre-commit", "#!/bin/sh\nkill -9 $$\n", 137, None);
}

#[test]
fn a_commit_msg_edit_is_committed_and_a_repeat_is_same() {
    let (fx, z) = one_commit_zone();
    fx.install_hook("commit-msg", "#!/bin/sh\n{ printf 'Hooked: '; cat \"$1\"; } > \"$1.tmp\"\nmv \"$1.tmp\" \"$1\"\n");

    let first = made(fx.squash(ZONE, Some("Fix the guard")).unwrap());
    let expected = format!(
        "Hooked: Fix the guard\n\n- r1: add z\n\n{WUJI_CHANGE_ID_KEY}: {}\n{WUJI_ZONE_KEY}: land\nWuji-Squash-Of: {z}\n",
        first.change_id.as_str()
    );
    assert_eq!(fx.message(&first.commit.to_string()), expected);
    assert!(fx.oplog().is_some());
    let before = fx.observe();

    let again = fx.squash(ZONE, Some("Fix the guard")).unwrap();
    assert_eq!(again, SquashAnswer::Same(first.clone()));
    assert_eq!(fx.ref_of(SQUASH_REF), Some(first.commit.to_string()));
    assert_eq!(fx.observe(), before);
}

#[test]
fn a_refusing_pre_commit_refuses_a_repeat_that_would_be_same() {
    let (fx, _) = one_commit_zone();
    let first = made(fx.squash(ZONE, Some("Fix the guard")).unwrap());
    let before = fx.observe();
    fx.install_hook("pre-commit", "#!/bin/sh\nprintf 'repeat output\n'\nprintf 'repeat error\n' >&2\nexit 7\n");

    let Err(HookedCommitSquashError::Refused(refusal)) = fx.squash(ZONE, Some("Fix the guard")) else {
        panic!("pre-commit must refuse the repeat");
    };
    assert_eq!(refusal, HookedCommitRefusal {
        hook: "pre-commit", code: 7, output: "repeat output\nrepeat error\n".into(),
    });
    assert_eq!(fx.ref_of(SQUASH_REF), Some(first.commit.to_string()));
    assert_eq!(fx.observe(), before);
}

#[test]
fn a_commit_msg_hook_that_drops_the_trailers_is_unreadable_and_moves_nothing() {
    let (fx, _) = one_commit_zone();
    fx.install_hook("commit-msg", "#!/bin/sh\nprintf 'subject\n' > \"$1\"\n");
    let before = fx.observe();

    let Err(HookedCommitSquashError::Unreadable { part, message }) = fx.squash(ZONE, Some("Fix the guard")) else {
        panic!("missing trailers must be unreadable");
    };
    assert_eq!(part, WUJI_CHANGE_ID_KEY);
    assert_eq!(message, "subject\n");
    assert_eq!(fx.ref_of(SQUASH_REF), None);
    assert_eq!(fx.observe(), before);
}

#[test]
fn a_commit_msg_hook_that_adds_a_malformed_change_id_is_unreadable_and_moves_nothing() {
    let (fx, z) = one_commit_zone();
    fx.install_malformed_id_hook(WUJI_CHANGE_ID_KEY);
    let before = fx.observe();

    let answer = fx.squash(ZONE, Some("Fix the guard"));
    let Err(HookedCommitSquashError::Unreadable { part, message }) = &answer else {
        panic!("expected Unreadable, got {answer:?}");
    };
    assert_eq!(part, WUJI_CHANGE_ID_KEY);
    assert!(message.contains(&format!("{WUJI_CHANGE_ID_KEY}: zzz\n{WUJI_CHANGE_ID_KEY}: ")));
    assert!(message.ends_with(&format!("Wuji-Squash-Of: {z}\n")));
    assert_eq!(fx.ref_of(SQUASH_REF), None);
    assert_eq!(fx.observe(), before);
}

#[test]
fn a_commit_msg_hook_that_adds_a_malformed_old_change_id_is_committed() {
    let (fx, _) = one_commit_zone();
    fx.install_malformed_id_hook("Mortar-Change-Id");

    let squash = made(fx.squash(ZONE, Some("Fix the guard")).unwrap());
    assert_eq!(fx.ref_of(SQUASH_REF), Some(squash.commit.to_string()));
    let message = fx.message(&squash.commit.to_string());
    let both = format!("Mortar-Change-Id: zzz\n{WUJI_CHANGE_ID_KEY}: {}\n", squash.change_id.as_str());
    assert!(message.contains(&both), "{message:?} lacks {both:?}");
}

#[test]
fn nothing_and_conflicted_run_no_hooks() {
    for conflict in [false, true] {
        let fx = Fixture::new();
        let expected = if conflict {
            let origin = fx.commit_on(&fx.base, &[("f", "origin\n")], "origin f", None);
            fx.set_branch("main", &origin);
            let zone = fx.commit_on(&fx.base, &[("f", "zone\n")], "zone f", Some("r1"));
            fx.set_branch("zone/land", &zone);
            SquashAnswer::Conflicted { files: vec!["f".into()] }
        } else {
            fx.set_branch("zone/land", &fx.base);
            SquashAnswer::Nothing { source: oid(&fx.base) }
        };
        fx.install_hook("pre-commit", "#!/bin/sh\nexit 7\n");
        fx.install_hook("commit-msg", "#!/bin/sh\nexit 9\n");

        let answer = fx.squash(ZONE, None).unwrap();
        assert_eq!(answer, expected, "conflict={conflict}");
        assert_eq!(fx.ref_of(SQUASH_REF), None, "conflict={conflict}");
    }
}
