use std::process::Output;

use serde_json::Value;
use wuji_api::GitRepo;

use crate::support::{raw, write, Fixture};

pub const DEVELOP: &str = "refs/heads/develop-3.3.x";
pub const CANDIDATE: &str = "refs/heads/candidate-3.3.x";

pub fn policy(remotes: &str) -> String {
    format!(r#"version = 1
[version_source]
kind = "tags"
tag = "v{{major}}.{{minor}}.{{patch}}"
[line]
base = "develop"
[[line.branch]]
role = "develop"
name = "develop-{{major}}.{{minor}}.x"
[[line.branch]]
role = "candidate"
name = "candidate-{{major}}.{{minor}}.x"
[publish]
remotes = [{remotes}]
"#)
}

pub fn commit_policy(f: &Fixture, contents: &str) -> String {
    write(f.git.repo(), ".wuji/release.toml", contents.as_bytes());
    raw(&f.git, &["add", ".wuji/release.toml"]);
    raw(&f.git, &["commit", "-qm", "release policy"]);
    raw(&f.git, &["update-ref", "refs/heads/main", "HEAD"]);
    text(&raw(&f.git, &["rev-parse", "HEAD"]))
}

pub fn remote(f: &Fixture, name: &str) {
    let path = f.root.join(format!("{name}.git"));
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", path.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", name, path.to_str().unwrap()]);
}

pub fn ready() -> (Fixture, String) {
    let f = Fixture::new();
    remote(&f, "origin");
    let id = commit_policy(&f, &policy("\"origin\""));
    raw(&f.git, &["branch", "develop", &id]);
    raw(&f.git, &["tag", "v3.2.4", &id]);
    for branch in ["refs/heads/develop-3.2.x", "refs/heads/candidate-3.2.x"] {
        raw(&f.git, &["update-ref", branch, f.base.as_str()]);
        put_remote(&f, "origin", branch, f.base.as_str());
    }
    (f, id)
}

pub fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap().trim().to_owned()
}

pub fn local(f: &Fixture, branch: &str) -> String {
    text(&raw(&f.git, &["for-each-ref", "--format=%(objectname)", branch]))
}

pub fn remote_ref(f: &Fixture, remote: &str, branch: &str) -> String {
    let dir = f.root.join(format!("{remote}.git"));
    text(&raw(&f.git, &["--git-dir", dir.to_str().unwrap(), "for-each-ref", "--format=%(objectname)", branch]))
}

pub fn put_remote(f: &Fixture, remote: &str, branch: &str, id: &str) {
    raw(&f.git, &["push", "-q", remote, &format!("{id}:{branch}")]);
}

pub fn protected(f: &Fixture) -> Vec<String> {
    let branches = ["refs/heads/main", "refs/heads/develop", "refs/heads/develop-3.2.x", "refs/heads/candidate-3.2.x"];
    let mut refs: Vec<_> = branches.iter().map(|branch| local(f, branch)).collect();
    for remote in ["origin", "mirror"] {
        if f.root.join(format!("{remote}.git")).exists() {
            refs.extend(branches.iter().map(|branch| remote_ref(f, remote, branch)));
        }
    }
    refs
}

pub fn command(f: &Fixture, args: &[&str]) -> Output {
    let before = protected(f);
    let output = f.command(f.git.repo(), args).output().unwrap();
    assert_eq!(protected(f), before, "an existing main, develop, or earlier release branch moved");
    output
}

pub fn answer(output: Output, verb: &str, exit: i32, outcome: &str) -> Value {
    crate::json::check(output.clone(), verb, exit, outcome);
    serde_json::from_slice(&output.stdout).unwrap()
}

pub fn feature(f: &Fixture, exit: i32, outcome: &str) -> Value {
    answer(command(f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", exit, outcome)
}
