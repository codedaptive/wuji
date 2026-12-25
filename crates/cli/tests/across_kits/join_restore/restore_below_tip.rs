use super::caller::caller;
use super::commit::commit;
use super::git_out::git_out;
use super::restore_support::{ACTOR, REQUEST, ZONE};
use super::support::Fixture;
use super::tree::tree;
use crate::support::{with_op_log, with_store};
use wuji_types::OpCaller;
use wuji_api::LogOps;
use std::{fs, path::PathBuf};
use wuji_api::GitRefs;
use wuji_types::{ApplyOutcome, JoinAnswer, JoinRunError, OpPhase, PausedJoin, RestoredJoin};

#[test]
fn restore_of_a_pause_below_the_request_tip_answers_the_paused_commit_and_the_request_tip() {
    let f = Fixture::new();
    let base = f.git.read_ref("refs/heads/main").unwrap().unwrap();
    let c1 = commit(
        &f,
        &tree(&f, &[("ok.txt", b"request\n")]),
        &base,
        "request\n",
    );
    let c2 = commit(
        &f,
        &tree(&f, &[("ok.txt", b"request\n"), ("later.txt", b"later\n")]),
        &c1,
        "later\n",
    );
    let zone = commit(&f, &tree(&f, &[("ok.txt", b"zone\n")]), &base, "zone\n");
    for (name, value) in [
        (REQUEST.to_string(), &c2),
        (format!("refs/heads/zone/{ZONE}"), &zone),
    ] {
        git_out(&f, &["update-ref", &name, value.as_str()]);
    }
    let answer = caller(&f.git, &f.repo.path, |_log| {
        join::join_settling(
            &f.git,
            _log,
            &wuji_system::System,
            &f.repo.path,
            ZONE,
            REQUEST,
            ACTOR,
            &wuji_types::Receipts(&|_| false),
        )
        .map(|settled| settled.answer)
    })
    .unwrap();
    assert!(
        matches!(answer, JoinAnswer::Conflicted { commit, files, .. }
        if commit == c1 && files == vec![PathBuf::from("ok.txt")])
    );
    let caller_tree = tree(&f, &[("ok.txt", b"resolved\n")]);
    let resolve = || {
        caller(&f.git, &f.repo.path, |_log| {
            join::resolve_on_base_settling(
                &f.git,
                _log,
                &wuji_system::System,
                &f.repo.path,
                &caller_tree,
                ACTOR,
                &wuji_types::Receipts(&|_| false),
            )
            .map(|settled| settled.answer.0)
        })
    };
    assert_eq!(
        resolve().unwrap(),
        JoinAnswer::FilesWritten {
            commit: c1.clone(),
            files: vec![PathBuf::from("ok.txt")],
            skipped: vec![],
            gitlinks: vec![],
        }
    );
    fs::write(f.repo.path.join("ok.txt"), b"resolved\n").unwrap();
    assert!(matches!(resolve().unwrap(), JoinAnswer::Rebased { .. }));
    let common = f.repo.path.join(".git");
    let log = with_store(&common, |store| oplog::read_valued_log_in(store)).unwrap();
    let mut records = log
        .records
        .into_iter()
        .filter(|v| v.record.kind == "join-rebase" && v.record.phase == OpPhase::Done);
    let op = records.next().unwrap();
    assert!(records.next().is_none());
    let undo_caller = OpCaller {
        key: format!("undo:{}", op.record.op_id),
        actor: ACTOR.into(),
        reason: "undo resolve".into(),
    };
    let undone = caller(&f.git, &f.repo.path, |_log| {
        with_op_log(&f.git, &common, |log| log.undo(&[REQUEST.into()], &undo_caller, &[]))
            .map_err(JoinRunError::Oplog)
    })
    .unwrap();
    assert!(matches!(undone, ApplyOutcome::Done(_)));
    assert_eq!(f.git.read_ref(REQUEST).unwrap(), Some(c2.clone()));
    let paused = PausedJoin {
        commit: c1,
        request_tip: c2,
        files: vec![PathBuf::from("ok.txt")],
    };
    let state = common.join("wuji-join.json");
    let restore = || {
        caller(&f.git, &f.repo.path, |_log| {
            join::restore_join_state(&f.git, &wuji_system::System, &f.repo.path, &op)
        })
    };
    assert_eq!(
        restore().unwrap(),
        RestoredJoin::Restored {
            state: state.clone(),
            paused: paused.clone()
        }
    );
    assert_eq!(
        restore().unwrap(),
        RestoredJoin::AlreadyRestored { state, paused }
    );
}
