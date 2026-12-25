// codechi:test rit
use crate::{evidence::Guarded, json::check, support::{raw, set_identity, with_store, write_fixture_rule, ZONE}};
use gitio::Git;
use std::{fs, path::Path};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{Oid, OpPhase};

const MAIN: &str = "refs/heads/main";
const INCOMING: &str = "refs/wuji/incoming/";

struct Batch {
    clone: Guarded,
    tip: Oid,
    evidence: [(String, Oid); 2],
}

impl Batch {
    fn landed() -> Self {
        let clone = Guarded::new();
        let setup = clone.command(&testkit::real_git(), &["update-ref", ZONE, clone.candidate().as_str()]).output().unwrap();
        assert!(setup.status.success(), "{setup:?}");
        let squash = Oid::parse(clone.app(&["squash", "core"], 0, "squashed").text("commit")).unwrap();
        clone.record("approval", &squash);
        clone.app(&["land", squash.as_str()], 0, "landed");
        let git = &clone.h.f.git;
        let tip = git.read_ref("refs/heads/integration").unwrap().unwrap();
        assert_ne!(tip, clone.h.f.base);
        clone.record("ccjin-proven", &tip);
        let evidence = [format!("refs/wuji/evidence/{squash}/approval"), format!("refs/wuji/evidence/{tip}/ccjin-proven")]
            .map(|name| { let record = git.read_ref(&name).unwrap().unwrap(); (name, record) });
        Self { clone, tip, evidence }
    }

    fn guarded_origin(&self, required: &str, advance: bool) -> Git {
        let f = &self.clone.h.f;
        let origin = Git::new(f.root.join("receiver"));
        let path = origin.repo().to_str().unwrap();
        raw(&f.git, &["clone", "-q", self.clone.h.bare.to_str().unwrap(), path]);
        raw(&f.git, &["remote", "set-url", "origin", path]);
        set_identity(origin.repo());
        if advance {
            raw(&origin, &["commit", "--allow-empty", "-qm", "another publisher"]);
        }
        raw(&origin, &["checkout", "-q", "--detach"]);
        write_fixture_rule(origin.repo(), &f.init_args, &["--require-publish", required]).unwrap();
        self.clone.h.run(origin.repo(), &["guard", "install"], 0, "installed");
        origin
    }

    fn publish(&self, origin: &Git) {
        assert!(self.clone.app(&["publish"], 0, "published").flag("pushed"));
        assert_eq!(origin.read_ref(MAIN).unwrap().as_ref(), Some(&self.tip));
        assert!(origin.list_refs(INCOMING).unwrap().is_empty());
        for (name, record) in &self.evidence {
            assert_eq!(origin.read_ref(name).unwrap().as_ref(), Some(record));
        }
    }

    fn received_once(&self, origin: &Git) {
        self.publish(origin);
        let log = with_store(&origin.common_dir().unwrap(), |store| oplog::read_op_log_in(store)).unwrap();
        let done = |kind: &str| log.records.iter().filter(|r| r.phase == OpPhase::Done && r.kind == kind).collect::<Vec<_>>();
        let received = done("publish-received");
        assert_eq!(received.len(), 1);
        assert_eq!(received[0].moves[0].refname, MAIN);
        assert_eq!(received[0].moves[0].new, self.tip);
        let fetched = done("evidence-fetched");
        assert_eq!(fetched.len(), self.evidence.len());
        for (name, record) in &self.evidence {
            assert!(fetched.iter().any(|op| matches!(op.moves.as_slice(), [m] if m.old.is_none() && &m.refname == name && &m.new == record)));
        }
    }
}

#[test]
fn guarded_batch_installs_the_records_and_moves_main_once() {
    let batch = Batch::landed();
    batch.received_once(&batch.guarded_origin("ccjin-proven", false));
}

#[test]
fn missing_origin_name_leaves_both_repositories_unchanged() {
    let batch = Batch::landed();
    let origin = batch.guarded_origin("release", false);
    let log = oplog_files::oplog_path(&origin.common_dir().unwrap());
    let landing = batch.clone.h.f.common.join("wuji/landing.json");
    let snapshot = || (batch.clone.observe(), fs::read(&landing).unwrap(), raw(&origin, &["for-each-ref"]), fs::read(&log).ok());
    let before = snapshot();
    let refused = batch.clone.app(&["publish"], 3, "push-refused");
    assert_eq!(refused.text("refname"), MAIN);
    assert_eq!(refused.text("refusal"), "the origin's rule lacks release");
    assert!(!refused.flag("pushed"));
    assert_eq!(snapshot(), before);
}

#[test]
fn attached_worktree_of_the_guarded_origin_is_reported() {
    let batch = Batch::landed();
    let origin = batch.guarded_origin("ccjin-proven", false);
    let worktree = batch.clone.h.f.root.join("receiver-main");
    raw(&origin, &["worktree", "add", "-q", worktree.to_str().unwrap(), "main"]);
    let log = oplog_files::oplog_path(&origin.common_dir().unwrap());
    let landing = batch.clone.h.f.common.join("wuji/landing.json");
    let snapshot = || (batch.clone.observe(), fs::read(&landing).unwrap(), raw(&origin, &["for-each-ref"]), fs::read(&log).ok());
    let before = snapshot();
    let refused = batch.clone.app(&["publish"], 3, "checked-out");
    assert_eq!(snapshot(), before);
    assert!(origin.list_refs(INCOMING).unwrap().is_empty());
    assert_eq!(refused.text("branch"), "main");
    let paths = refused.strings("checked_out");
    assert_eq!(paths.len(), 1);
    assert_eq!(fs::canonicalize(&paths[0]).unwrap(), fs::canonicalize(&worktree).unwrap());
    assert!(!refused.flag("pushed"));
    assert_eq!(refused.strings("lines"), &[
        format!("main is checked out at {}, so moving it would leave that checkout's files behind the branch", paths[0]),
        "nothing was pushed or moved".to_string(),
    ]);
}

#[test]
fn another_publishers_tip_refuses_the_lease() {
    let batch = Batch::landed();
    let origin = batch.guarded_origin("ccjin-proven", true);
    let other = origin.read_ref(MAIN).unwrap().unwrap();
    assert_ne!(other, batch.clone.h.f.base);
    let mut command = batch.clone.command(Path::new(env!("CARGO_BIN_EXE_ccwuji")), &["--json", "--actor", "other", "evidence", "add", "ccjin-proven", other.as_str()]);
    check(command.current_dir(origin.repo()).output().unwrap(), "evidence", 0, "recorded");
    let before = raw(&origin, &["for-each-ref"]);
    batch.clone.app(&["publish"], 3, "origin-moved");
    assert_eq!(raw(&origin, &["for-each-ref"]), before);
    assert!(origin.list_refs(INCOMING).unwrap().is_empty());
    assert_eq!(batch.clone.h.f.git.read_ref(MAIN).unwrap(), Some(other));
}

#[cfg(unix)]
#[test]
fn repeat_after_incoming_push_finishes_once() {
    use std::os::unix::{fs::symlink, process::ExitStatusExt};
    use testkit::{path_with_first, run_with_kill_gate, write_git_path_kill_shim, KillPoint};
    let batch = Batch::landed();
    let origin = batch.guarded_origin("ccjin-proven", false);
    let f = &batch.clone.h.f;
    let shim = f.root.join("kill-shim");
    fs::create_dir(&shim).unwrap();
    symlink(env!("CARGO_BIN_EXE_ccwuji"), shim.join("ccwuji")).unwrap();
    write_git_path_kill_shim(&shim, 1, KillPoint::Before).unwrap();
    let mut command = batch.clone.h.command(f.git.repo(), &["publish"]);
    command.env("PATH", path_with_first(&shim));
    let output = run_with_kill_gate(&mut command, &f.root).unwrap();
    assert_eq!(output.status.signal(), Some(9), "{output:?}");
    assert_eq!(origin.read_ref(&format!("{INCOMING}{}/commit", batch.tip)).unwrap().as_ref(), Some(&batch.tip));
    assert_eq!(origin.read_ref(MAIN).unwrap().as_ref(), Some(&f.base));
    batch.received_once(&origin);
}

#[test]
fn plain_bare_origin_receives_branch_and_evidence_without_an_op_log() {
    let batch = Batch::landed();
    batch.publish(&Git::new(&batch.clone.h.bare));
    assert!(!oplog_files::oplog_path(&batch.clone.h.bare).exists());
}
