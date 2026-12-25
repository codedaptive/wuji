// codechi:test rit
//! SPEC-land 10 RIT: cli::{run_evidence, run_land, run_publish, run_guard_hook} joins
//! land::{record_evidence, land_batch_checked_settling, publish_with_push_judged_recorded, read_guard_evidence,
//! guard_decide_with_packs} and real Gitio/Oplog through the binary and installed Git hooks.
//! Each Harness owns its throwaway repositories; raw Git is the independent ref/state oracle.
use crate::{bisect_backup::fixture::Harness, json::{check, Report}, support::{write_fixture_rule, ZONE}};
use gitio::Git;
use std::{fs, path::Path, process::{Command, Output}};
use testkit::{path_with_first, real_git};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::Oid;

const MAIN: &str = "refs/heads/main";
const INTEGRATION: &str = "refs/heads/integration";

pub(super) struct Guarded { pub(super) h: Harness }
impl Guarded {
    pub(super) fn new() -> Self {
        let h = Harness::new();
        write_fixture_rule(h.f.git.repo(), &h.f.init_args,
            &["--require-land", "approval", "--require-publish", "ccjin-proven"]).unwrap();
        let g = Self { h };
        g.app(&["guard", "install"], 0, "installed");
        g
    }
    pub(super) fn command(&self, program: &Path, words: &[&str]) -> Command {
        let mut c = self.h.f.command(self.h.f.git.repo(), &[]);
        // Preserve Fixture's isolated home/temp/git environment for both the binary and raw Git's hook children.
        c = replace_program(c, program);
        c.env("PATH", path_with_first(Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap())).args(words);
        c
    }
    pub(super) fn app(&self, words: &[&str], exit: i32, outcome: &str) -> Report {
        let mut c = self.command(Path::new(env!("CARGO_BIN_EXE_ccwuji")), &["--json", "--actor", "evidence-rit"]);
        check(c.args(words).output().unwrap(), words[0], exit, outcome)
    }
    pub(super) fn candidate(&self) -> Oid {
        self.h.f.commit(&self.h.f.base, &[("src/file", b"evidence-bound work\n")], "evidence-bound work\n")
    }
    pub(super) fn record(&self, name: &str, commit: &Oid) -> String {
        self.app(&["evidence", "add", name, commit.as_str()], 0, "recorded").text("ref").to_string()
    }
    pub(super) fn observe(&self) -> Vec<Vec<u8>> {
        let (refs, index, log, bytes) = self.h.f.observe();
        vec![refs, index, log.unwrap_or_default(), bytes, self.h.remote_refs(),
            fs::read(self.h.f.common.join("wuji/landing.json")).unwrap_or_default()]
    }
    fn refused_git(&self, words: &[&str], why: &str) {
        let before = self.observe();
        let output: Output = self.command(&real_git(), words).output().unwrap();
        assert!(!output.status.success(), "direct write unexpectedly allowed: {output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains(why), "wrong refusal: {output:?}");
        assert_eq!(self.observe(), before, "refusal changed refs, index, log, work bytes, remote or landing state");
    }
}

// Command has no set_program: copy the fixture's already-isolated environment and cwd, not its binary/arguments.
fn replace_program(template: Command, program: &Path) -> Command {
    let mut command = Command::new(program);
    command.current_dir(template.get_current_dir().unwrap()).env_clear();
    for (key, value) in template.get_envs() {
        if let Some(value) = value { command.env(key, value); }
    }
    command.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    command
}

#[test]
fn evidenced_commit_still_cannot_move_origin_without_wujis_op() {
    let g = Guarded::new(); let candidate = g.candidate();
    let record = g.record("ccjin-proven", &candidate);
    assert!(g.h.f.git.read_ref(&record).unwrap().is_some(), "the target really carries its publish evidence");
    assert_ne!(candidate, g.h.f.base);
    g.refused_git(&["update-ref", MAIN, candidate.as_str(), g.h.f.base.as_str()], "only Wuji moves refs/heads/main");
    assert_eq!(g.h.f.git.read_ref(MAIN).unwrap(), Some(g.h.f.base.clone()));
}

#[test]
fn direct_evidence_ref_create_update_and_delete_are_refused_by_the_installed_binary() {
    let g = Guarded::new(); let candidate = g.candidate();
    let refname = g.record("approval", &candidate);
    let held = g.h.f.git.read_ref(&refname).unwrap().unwrap();
    let forged = format!("refs/wuji/evidence/{candidate}/forged");
    for words in [
        vec!["update-ref", forged.as_str(), candidate.as_str()],
        vec!["update-ref", refname.as_str(), candidate.as_str(), held.as_str()],
        vec!["update-ref", "-d", refname.as_str(), held.as_str()],
    ] {
        g.refused_git(&words, "only Wuji creates refs/wuji/evidence/");
    }
    assert_eq!(g.h.f.git.read_ref(&forged).unwrap(), None);
    assert_eq!(g.h.f.git.read_ref(&refname).unwrap(), Some(held));
}

#[test]
fn checked_binary_publish_without_tip_evidence_exits_three_and_pushes_nothing() {
    let g = Guarded::new(); let candidate = g.candidate();
    let setup = g.command(&real_git(), &["update-ref", ZONE, candidate.as_str()]).output().unwrap();
    assert!(setup.status.success(), "guarded fixture zone setup failed: {setup:?}");
    let squash = g.app(&["squash", "core"], 0, "squashed");
    let squash = Oid::parse(squash.text("commit")).unwrap();
    g.record("approval", &squash);
    g.app(&["land", squash.as_str()], 0, "landed");
    let tip = g.h.f.git.read_ref(INTEGRATION).unwrap().unwrap();
    assert_ne!(tip, g.h.f.base);
    let before = g.observe();
    let refused = g.app(&["publish"], 3, "evidence-missing");
    assert_eq!(refused.text("commit"), tip.as_str());
    assert_eq!(refused.strings("missing"), &["ccjin-proven"]);
    assert!(!refused.flag("pushed"));
    assert_eq!(g.observe(), before, "refusal must not push, move refs, write an intent or change landing state");
    assert_eq!(Git::new(&g.h.bare).read_ref(MAIN).unwrap(), Some(g.h.f.base.clone()));
    // The same guarded path succeeds once the exact integration tip has evidence: not a broken-hook oracle.
    let evidence = g.record("ccjin-proven", &tip);
    let done = g.app(&["publish"], 0, "published");
    assert!(done.flag("pushed"));
    let remote = Git::new(&g.h.bare);
    assert_eq!(remote.read_ref(MAIN).unwrap(), Some(tip.clone()));
    assert_eq!(g.h.f.git.read_ref(MAIN).unwrap(), Some(tip));
    assert_eq!(remote.read_ref(&evidence).unwrap(), g.h.f.git.read_ref(&evidence).unwrap());
}
