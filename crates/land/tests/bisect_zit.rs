// codechi:test zit
use git_memory::GitMemory;
use land::bisect;
use oplog_memory::LogMemory;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use system_memory::{Answer, Memory};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs};
use wuji_types::{
    BisectAnswer, BisectError, BisectNotFound, LandRefs, ProbeOutcome, RefUpdate, TestCommand, UpdateRefsOutcome,
};

#[test]
fn bisect_reports_probe_outcomes_and_removes_worktrees() {
    let limit = Duration::from_secs(3);
    for (name, answer, expected, outcome) in [
        ("pass", Answer::Exited { code: Some(0), stderr: vec![] }, BisectNotFound::FailedPasses, ProbeOutcome::Passed),
        ("failure", Answer::Exited { code: Some(1), stderr: vec![] }, BisectNotFound::LastPassFails, ProbeOutcome::Failed { code: Some(1) }),
        ("timeout", Answer::TimedOut { stderr: vec![] }, BisectNotFound::LastPassFails, ProbeOutcome::TimedOut { limit }),
    ] {
        let system = Arc::new(Memory::new());
        let git = GitMemory::new("/repo").with_files(system.clone());
        let log = LogMemory::new(&git);
        let tree = git.tree_of_files(&[]).unwrap();
        let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
        let tip = git.commit_tree(&tree, &[base.clone()], "landing", None, None).unwrap();
        assert_eq!(git.update_refs(&[RefUpdate { refname: "refs/heads/main".into(), old: None, new: tip.clone() }]).unwrap(), UpdateRefsOutcome::Updated);
        let program = Path::new("/bin/probe");
        system.set_answer(program, answer);
        let command = TestCommand { program: program.into(), args: vec!["arg".into()] };
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let report = bisect(&git, &log, system.as_ref(), Path::new("/probes"), &refs, &base, &tip, &command, limit).unwrap();
        assert_eq!(report.answer, BisectAnswer::NotFound(expected), "{name}");
        assert_eq!(report.probes[0].commit, tip, "{name}");
        assert_eq!(report.probes[0].outcome, outcome, "{name}");
        assert_eq!(report.probes[0].folder, Path::new("/probes/wuji-bisect-memory-op-1"), "{name}");
        let expected_count = if name == "pass" { 1 } else { 2 };
        assert_eq!(report.probes.len(), expected_count, "{name}");
        let calls = system.calls();
        assert_eq!(calls.len(), expected_count, "{name}");
        for (index, (probe, call)) in report.probes.iter().zip(&calls).enumerate() {
            assert_eq!(probe.folder, Path::new("/probes").join(format!("wuji-bisect-memory-op-{}", index + 1)), "{name}");
            assert_eq!(call.program, program, "{name}");
            assert_eq!(call.argv, command.args, "{name}");
            assert_eq!(call.folder, probe.folder, "{name}");
            assert_eq!(call.limit, limit, "{name}");
            assert_eq!(system.entry(&probe.folder).unwrap(), None, "{name}");
        }
        assert_eq!(git.worktree_list().unwrap().len(), 1, "{name}");
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(tip), "{name}");
    }
}

#[test]
fn bisect_cleans_up_when_the_command_cannot_start() {
    let system = Arc::new(Memory::new());
    let git = GitMemory::new("/repo").with_files(system.clone());
    let log = LogMemory::new(&git);
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let tip = git.commit_tree(&tree, &[base.clone()], "landing", None, None).unwrap();
    assert_eq!(git.update_refs(&[RefUpdate { refname: "refs/heads/main".into(), old: None, new: tip.clone() }]).unwrap(), UpdateRefsOutcome::Updated);
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let command = TestCommand { program: "/missing".into(), args: vec![] };
    let result = bisect(&git, &log, system.as_ref(), Path::new("/probes"), &refs, &base, &tip, &command, Duration::from_secs(3));
    assert!(matches!(result, Err(BisectError::ProbeCouldNotRun { commit, .. }) if commit == tip));
    assert_eq!(system.entry(Path::new("/probes/wuji-bisect-memory-op-1")).unwrap(), None);
    assert_eq!(git.worktree_list().unwrap().len(), 1);
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(tip));
}

#[test]
fn bisect_refuses_commits_outside_the_origin_first_parent_line() {
    for last_pass_is_side in [true, false] {
        let system = Arc::new(Memory::new());
        let git = GitMemory::new("/repo").with_files(system.clone());
        let log = LogMemory::new(&git);
        let tree = git.tree_of_files(&[]).unwrap();
        let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
        let side = git.commit_tree(&tree, &[base.clone()], "side", None, None).unwrap();
        let main = git.commit_tree(&tree, &[base.clone()], "main", None, None).unwrap();
        let tip = git.commit_tree(&tree, &[main, side.clone()], "merge", None, None).unwrap();
        assert_eq!(git.update_refs(&[RefUpdate { refname: "refs/heads/main".into(), old: None, new: tip.clone() }]).unwrap(), UpdateRefsOutcome::Updated);
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let command = TestCommand { program: "/probe".into(), args: vec![] };
        let (last_pass, failed) = if last_pass_is_side { (&side, &tip) } else { (&base, &side) };
        let result = bisect(&git, &log, system.as_ref(), Path::new("/probes"), &refs, last_pass, failed, &command, Duration::from_secs(3));
        if last_pass_is_side {
            assert!(matches!(result, Err(BisectError::OffTheLine { last_pass, failed }) if last_pass == side && failed == tip));
        } else {
            assert!(matches!(result, Err(BisectError::NotOnOrigin { failed, origin_branch }) if failed == side && origin_branch == "main"));
        }
        assert_eq!(system.entry(Path::new("/probes")).unwrap(), None);
        assert_eq!(git.worktree_list().unwrap().len(), 1);
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(tip));
    }
}
