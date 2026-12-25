// codechi:test rit
use wuji_api::{GitFolder, GitObjects, GitRepo};
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use std::{fs, io::ErrorKind, panic::catch_unwind, process::Command};
use testkit::{raw_git, test_child};
use wuji_types::{HookedCommitOutcome, SigningFailed};

fn signing_cases(form: &str) {
    match Command::new("ssh-keygen").arg("-?").output() {
        Err(error) if error.kind() == ErrorKind::NotFound =>
            panic!("ssh-keygen is not installed: signed_commits needs it"),
        Err(error) => panic!("ssh-keygen could not start: {error}"),
        Ok(_) => {}
    }
    let mut failed = Vec::new();
    for name in ["signed", "unset", "missing-key"] {
        let result = catch_unwind(|| {
            let home = repo();
            let output = test_child("signed_commits::worker").unwrap()
                .env("HOME", &home.path)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_AUTHOR_NAME", "Wuji Test")
                .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
                .env("GIT_COMMITTER_NAME", "Wuji Test")
                .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
                .env_remove("SSH_AUTH_SOCK")
                .env_remove("GPG_AGENT_INFO")
                .env("SIGNING_CASE", name)
                .env("SIGNING_FORM", form)
                .output().unwrap();
            assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("test result: ok. 1 passed; 0 failed;"),
                "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        });
        if result.is_err() { failed.push(name); } else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}

#[test]
fn commit_tree_signing() { signing_cases("tree"); }

#[test]
fn commit_with_hooks_signing() { signing_cases("hooks"); }

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let name = std::env::var("SIGNING_CASE").unwrap();
    let form = std::env::var("SIGNING_FORM").unwrap();
    let r = repo();
    let contents = tree(&r.git, &[("file", b"contents\n")]);
    let parent = commit(&r.git, &contents, &[], "parent\n");
    set_ref(&r.git, "refs/heads/main", &parent);
    raw_git(&r.git.repo(), &["symbolic-ref", "HEAD", "refs/heads/main"], &raw_opts());

    let key = r.path.join("key");
    let generated = Command::new("ssh-keygen")
        .args(["-t", "ed25519", "-N", "", "-f"]).arg(&key).arg("-q").output().unwrap();
    assert!(generated.status.success(), "{}", String::from_utf8_lossy(&generated.stderr));
    let allowed = r.path.join("allowed_signers");
    let public_key = fs::read_to_string(key.with_extension("pub")).unwrap();
    fs::write(&allowed, format!("test@example.invalid {public_key}")).unwrap();
    raw_git(&r.git.repo(), &["config", "gpg.format", "ssh"], &raw_opts());
    for (setting, value) in [
        ("user.signingKey", if name == "missing-key" { r.path.join("absent") } else { key }),
        ("gpg.ssh.allowedSignersFile", allowed),
    ] {
        raw_git(&r.git.repo(), &["config", setting, value.to_str().unwrap()], &raw_opts());
    }
    if name != "unset" {
        raw_git(&r.git.repo(), &["config", "commit.gpgSign", "true"], &raw_opts());
    }
    let head = raw_git(&r.git.repo(), &["rev-parse", "HEAD"], &raw_opts()).stdout;
    let refs = raw_git(&r.git.repo(), &["for-each-ref"], &raw_opts()).stdout;
    let reachable = raw_git(&r.git.repo(), &["rev-list", "--all"], &raw_opts()).stdout;
    let answer = if form == "tree" {
        r.git.commit_tree(&contents, std::slice::from_ref(&parent), "signed test\n", None, None)
    } else {
        r.git.commit_with_hooks(&contents, std::slice::from_ref(&parent), "signed test\n", None, None)
            .map(|outcome| match outcome {
                HookedCommitOutcome::Committed { commit, .. } => commit,
                other => panic!("expected a commit, got {other:?}"),
            })
    };
    if name == "missing-key" {
        let error = answer.unwrap_err();
        let _: SigningFailed = error.signing_failed().expect("expected signing failure");
        assert!(error.args.is_empty(), "{:?}", error.args);
        assert_eq!(error.code, None);
        assert_eq!(raw_git(&r.git.repo(), &["rev-parse", "HEAD"], &raw_opts()).stdout, head);
        assert_eq!(raw_git(&r.git.repo(), &["for-each-ref"], &raw_opts()).stdout, refs);
        assert_eq!(raw_git(&r.git.repo(), &["rev-list", "--all"], &raw_opts()).stdout, reachable);
        return;
    }
    let id = answer.unwrap();
    if name == "signed" {
        raw_git(&r.git.repo(), &["verify-commit", id.as_str()], &raw_opts());
    } else {
        let commit = raw_git(&r.git.repo(), &["cat-file", "commit", id.as_str()], &raw_opts());
        assert!(!String::from_utf8(commit.stdout).unwrap().lines().any(|line| line.starts_with("gpgsig ")));
    }
}
