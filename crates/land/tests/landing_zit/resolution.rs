//! Resolved landing, refusals, repeat, recovery, back-out and resolution attribution in throwaway repositories.

use crate::fixture::{refs, Fixture, ACTOR, ID_A, ORIGIN_FILES, SQUASH_FILES};
use crate::plain_git::{commit, plain, tree, tree_with_entry};
use crate::require_evidence_done::require_evidence_done;
use crate::require_none::REQUIRE_NONE;
use gitio::Oid;
use join::Receipts;
use land::{
    back_out_batch, culprit_resolution, land_batch_checked_settling, land_batch_checked_with_resolution,
    read_landing_resolutions, read_landing_status, BatchBackOutAnswer, BatchLandAnswer, EvidenceChecked,
    EvidenceRule, LandError, ResolvedLandAnswer, Squash,
};
use oplog::{oplog_path, read_op_log, read_valued_log, ChangeId, OpPhase};
use std::path::{Path, PathBuf};

fn conflict(fx: &Fixture) -> (Squash, Oid, Oid) {
    let squash = fx.squash(&fx.base, &[("a.txt", "squash\n")], ID_A);
    let origin = fx.move_origin(&[("a.txt", "origin\n")]);
    let resolution = commit(&fx.git, &tree(&fx.git, &[("a.txt", "resolved\n")]), std::slice::from_ref(&origin), "resolve\n");
    (squash, origin, resolution)
}

fn resolved(fx: &Fixture, squash: &Squash, resolution: &Oid) -> Oid {
    let answer = land_batch_checked_with_resolution(&fx.git, &refs(), squash, resolution, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap();
    let ResolvedLandAnswer::Batch(BatchLandAnswer::Landed { integration }) = answer else {
        panic!("expected a resolved landing, got {answer:?}");
    };
    integration
}

fn values(fx: &Fixture, resolution: &Oid) -> Vec<(String, String)> {
    let blob = plain(&fx.repo.path, &["rev-parse", &format!("{resolution}:a.txt")], &[]);
    vec![("resolution".into(), resolution.to_string()), ("resolved a.txt".into(), String::from_utf8(blob).unwrap().trim().to_string())]
}

fn assert_no_landing(fx: &Fixture, origin: &Oid) {
    assert_eq!(fx.branch("integration"), *origin);
    assert_eq!(fx.landing_json(), None);
    assert!(read_op_log(&fx.common).unwrap().records.is_empty());
}

#[test]
fn resolved_landing_records_tree_state_op_and_attribution() {
    let fx = Fixture::new();
    let (squash, origin, resolution) = conflict(&fx);
    let merge = resolved(&fx, &squash, &resolution);
    let info = fx.git.commit_info(&merge).unwrap();
    assert_eq!(info.tree, fx.git.commit_info(&resolution).unwrap().tree);
    assert_eq!(info.parents, vec![origin.clone(), squash.commit.clone()]);
    assert_eq!(info.message, format!("land {ID_A} (land)\n"));
    assert_eq!(fx.branch("integration"), merge);
    assert_eq!(fx.landing_json(), Some(format!("{{\"change_id\":\"{ID_A}\",\"zone\":\"land\",\"squash\":\"{}\",\"origin_at_start\":\"{origin}\",\"integration\":\"{merge}\",\"resolution\":\"{resolution}\",\"resolved\":[\"a.txt\"]}}\n", squash.commit)));
    let records = read_valued_log(&fx.common).unwrap().records;
    let last = records.last().unwrap();
    assert_eq!((last.record.kind.as_str(), last.record.phase), ("land", OpPhase::Done));
    assert_eq!(last.values, values(&fx, &resolution));
    assert_eq!(read_landing_resolutions(&fx.git).unwrap(), Some(vec![(ID_A.to_string(), resolution.clone())]));
    assert_eq!(read_landing_status(&fx.git, &refs()).unwrap().unwrap().resolution, Some(resolution.clone()));
    assert_eq!(culprit_resolution(&fx.git, &merge).unwrap(), Some(resolution));
}

#[test]
fn fast_forward_is_not_conflicted() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let answer = land_batch_checked_with_resolution(&fx.git, &refs(), &squash, &fx.base, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap();
    assert_eq!(answer, ResolvedLandAnswer::NotConflicted);
    assert_no_landing(&fx, &fx.base);
}

#[test]
fn clean_merge_is_not_conflicted() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    let origin = fx.move_origin(&ORIGIN_FILES);
    let answer = land_batch_checked_with_resolution(&fx.git, &refs(), &squash, &origin, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap();
    assert_eq!(answer, ResolvedLandAnswer::NotConflicted);
    assert_no_landing(&fx, &origin);
}

#[test]
fn resolution_changing_a_path_outside_conflicts_is_refused() {
    let fx = Fixture::new();
    let (squash, origin, _) = conflict(&fx);
    let resolution = commit(&fx.git, &tree(&fx.git, &[("a.txt", "resolved\n"), ("x.txt", "extra\n")]), std::slice::from_ref(&origin), "resolve\n");
    let answer = land_batch_checked_with_resolution(&fx.git, &refs(), &squash, &resolution, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap();
    assert_eq!(answer, ResolvedLandAnswer::OutsideConflicts { paths: vec![PathBuf::from("x.txt")] });
    assert_no_landing(&fx, &origin);
}

#[test]
fn non_blob_resolution_at_conflicted_path_is_refused_without_state() {
    let rows = [
        ("gitlink", "160000 commit"),
        ("folder holding files", "040000 tree"),
    ];
    for (name, kind) in rows {
        let fx = Fixture::new();
        let (squash, origin, _) = conflict(&fx);
        let oid = if name == "gitlink" { fx.base.clone() } else { tree(&fx.git, &[("x.txt", "x\n")]) };
        let entry = format!("{kind} {oid}\ta.txt");
        let resolution = commit(&fx.git, &tree_with_entry(&fx.git, &[], &entry), std::slice::from_ref(&origin), "resolve\n");
        for attempt in 1..=if name == "gitlink" { 2 } else { 1 } {
            let answer = land_batch_checked_with_resolution(&fx.git, &refs(), &squash, &resolution, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false));
            if name == "gitlink" {
                assert!(matches!(&answer, Err(LandError::Git(e)) if e.stderr == "not a blob: \"a.txt\" is a \"commit\""), "{name}, attempt {attempt}: {answer:?}");
            } else {
                assert!(matches!(&answer, Ok(result) if matches!(&result.answer, EvidenceChecked::Done(ResolvedLandAnswer::OutsideConflicts { paths }) if paths == &[PathBuf::from("a.txt/x.txt")])), "{name}, attempt {attempt}: {answer:?}");
            }
            eprintln!("{name}, attempt {attempt}: landing state");
            assert_no_landing(&fx, &origin);
        }
    }
}

#[test]
fn missing_squash_evidence_refuses_resolved_landing() {
    let fx = Fixture::new();
    let (squash, origin, resolution) = conflict(&fx);
    let rule = EvidenceRule { land: vec!["approval".into()], publish: vec![] };
    let answer = land_batch_checked_with_resolution(&fx.git, &refs(), &squash, &resolution, ACTOR, Some(&rule), &Receipts(&|_: &Path| false)).unwrap().answer;
    assert_eq!(answer, EvidenceChecked::EvidenceMissing { commit: squash.commit, names: vec!["approval".into()] });
    assert_no_landing(&fx, &origin);
}

#[test]
fn repeat_ignores_a_different_resolution_and_keeps_the_log() {
    let fx = Fixture::new();
    let (squash, origin, resolution) = conflict(&fx);
    let merge = resolved(&fx, &squash, &resolution);
    let log = std::fs::read(oplog_path(&fx.common)).unwrap();
    let other = commit(&fx.git, &tree(&fx.git, &[("a.txt", "different\n")]), std::slice::from_ref(&origin), "other resolution\n");
    assert_eq!(resolved(&fx, &squash, &other), merge);
    assert_eq!(fx.branch("integration"), merge);
    assert_eq!(std::fs::read(oplog_path(&fx.common)).unwrap(), log);
}

#[cfg(unix)]
#[test]
fn killed_resolved_landing_resumes_with_values_via_plain_landing() {
    use oplog::recover;
    use std::os::unix::process::ExitStatusExt;
    use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint};

    let fx = Fixture::new();
    let (squash, origin, resolution) = conflict(&fx);
    let shim = fx.common.join("kill-shim");
    std::fs::create_dir(&shim).unwrap();
    write_git_path_kill_shim(&shim, 1, KillPoint::Before).unwrap();
    let mut command = test_child("resolution::resolved_land_worker").unwrap();
    command.env("PATH", path_with_first(&shim))
        .env("WUJI_TEST_REPO", &fx.repo.path)
        .env("WUJI_TEST_SQUASH", squash.commit.as_str())
        .env("WUJI_TEST_SOURCE", squash.source.as_str())
        .env("WUJI_TEST_RESOLUTION", resolution.as_str());
    let output = run_with_kill_gate(&mut command, &fx.repo.path).unwrap();
    assert_eq!(output.status.signal(), Some(9), "stdout: {}\nstderr: {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let state = fx.landing_json().unwrap();
    let merge = Oid::parse(state.split_once(",\"integration\":\"").unwrap().1.split_once('"').unwrap().0).unwrap();
    assert_eq!(state, format!("{{\"change_id\":\"{ID_A}\",\"zone\":\"land\",\"squash\":\"{}\",\"origin_at_start\":\"{origin}\",\"integration\":\"{merge}\",\"resolution\":\"{resolution}\",\"resolved\":[\"a.txt\"]}}\n", squash.commit));
    assert_eq!(fx.branch("integration"), origin);
    recover(&fx.git, &fx.common).unwrap();
    let answer = land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap();
    assert_eq!(answer, BatchLandAnswer::Landed { integration: merge.clone() });
    assert_eq!(fx.branch("integration"), merge);
    let records = read_valued_log(&fx.common).unwrap().records;
    let done = records.iter().rev().find(|r| r.record.kind == "land" && r.record.phase == OpPhase::Done).unwrap();
    assert_eq!(done.values, values(&fx, &resolution));
}

#[cfg(unix)]
#[test]
#[ignore = "SIGKILL subprocess entry point; run by the recovery case through test_child"]
fn resolved_land_worker() {
    let var = |key: &str| std::env::var(key).unwrap();
    let squash = Squash {
        commit: Oid::parse(&var("WUJI_TEST_SQUASH")).unwrap(),
        change_id: ChangeId::parse(ID_A).unwrap(),
        source: Oid::parse(&var("WUJI_TEST_SOURCE")).unwrap(),
        requests: vec!["r1".into()],
    };
    let git = gitio::Git::new(PathBuf::from(var("WUJI_TEST_REPO")));
    let resolution = Oid::parse(&var("WUJI_TEST_RESOLUTION")).unwrap();
    let answer = land_batch_checked_with_resolution(&git, &refs(), &squash, &resolution, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false));
    panic!("the kill shim returned without killing land: {answer:?}");
}

#[test]
fn back_out_drops_the_resolved_member() {
    let fx = Fixture::new();
    let (squash, origin, resolution) = conflict(&fx);
    resolved(&fx, &squash, &resolution);
    assert_eq!(back_out_batch(&fx.git, &refs(), ACTOR).unwrap(), BatchBackOutAnswer::BackedOut {
        change_id: ChangeId::parse(ID_A).unwrap(), change_ids: vec![ChangeId::parse(ID_A).unwrap()],
    });
    assert_eq!(fx.branch("integration"), origin);
    assert_eq!(fx.landing_json(), None);
}

#[test]
fn plain_merge_landing_has_no_resolution() {
    let fx = Fixture::new();
    let squash = fx.squash(&fx.base, &SQUASH_FILES, ID_A);
    fx.move_origin(&ORIGIN_FILES);
    let BatchLandAnswer::Landed { integration: merge } = land_batch_checked_settling(&fx.git, &refs(), &squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false)).map(require_evidence_done).unwrap() else {
        panic!("expected a plain merge landing");
    };
    assert_eq!(culprit_resolution(&fx.git, &merge).unwrap(), None);
    assert_eq!(read_landing_resolutions(&fx.git).unwrap(), Some(vec![]));
    assert_eq!(read_landing_status(&fx.git, &refs()).unwrap().unwrap().resolution, None);
}
