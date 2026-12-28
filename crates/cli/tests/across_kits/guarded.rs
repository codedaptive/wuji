// codechi:test rit
use crate::{bisect_backup::fixture::Harness, json::{check, Report}, support::raw};
use std::{fs, path::Path, process::{Command, Output}};
use testkit::{path_with_first, real_git};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::Oid;

const MAIN: &str = "refs/heads/main";

pub(super) struct Guarded { pub(super) h: Harness }
impl Guarded {
    pub(super) fn new() -> Self {
        let g = Self { h: Harness::new() };
        g.app(&["guard", "install"], 0, "installed");
        g
    }
    pub(super) fn command(&self, program: &Path, words: &[&str]) -> Command {
        let mut c = self.h.f.command(self.h.f.git.repo(), &[]);
        c = replace_program(c, program);
        c.env("PATH", path_with_first(Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap())).args(words);
        c
    }
    pub(super) fn app(&self, words: &[&str], exit: i32, outcome: &str) -> Report {
        let mut c = self.command(Path::new(env!("CARGO_BIN_EXE_ccwuji")), &["--json", "--actor", "guard-rit"]);
        check(c.args(words).output().unwrap(), words[0], exit, outcome)
    }
    pub(super) fn candidate(&self) -> Oid {
        self.h.f.commit(&self.h.f.base, &[("src/file", b"guarded work\n")], "guarded work\n")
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
fn direct_update_cannot_move_origin_without_wujis_op() {
    let g = Guarded::new(); let candidate = g.candidate();
    assert_ne!(candidate, g.h.f.base);
    g.refused_git(&["update-ref", MAIN, candidate.as_str(), g.h.f.base.as_str()], "only Wuji moves refs/heads/main");
    assert_eq!(g.h.f.git.read_ref(MAIN).unwrap(), Some(g.h.f.base.clone()));
}

#[test]
fn direct_evidence_ref_create_update_and_delete_are_refused_by_the_installed_binary() {
    let g = Guarded { h: Harness::new() };
    let candidate = g.candidate();
    let held = &g.h.f.base;
    let refname = format!("refs/wuji/evidence/{candidate}/approval");
    raw(&g.h.f.git, &["update-ref", &refname, held.as_str()]);
    g.app(&["guard", "install"], 0, "installed");
    let forged = format!("refs/wuji/evidence/{candidate}/forged");
    for (name, words) in [
        (&forged, vec!["update-ref", forged.as_str(), candidate.as_str()]),
        (&refname, vec!["update-ref", refname.as_str(), candidate.as_str(), held.as_str()]),
        (&refname, vec!["update-ref", "-d", refname.as_str(), held.as_str()]),
    ] {
        g.refused_git(&words, &format!("{name} is an evidence record; it is never created, moved or deleted"));
    }
    assert_eq!(g.h.f.git.read_ref(&forged).unwrap(), None);
    assert_eq!(g.h.f.git.read_ref(&refname).unwrap().as_ref(), Some(held));
}
