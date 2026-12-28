use std::process::Output;

use serde_json::Value;
use wuji_api::GitRepo;

use crate::ready_shape::ReadyShape;
use crate::support::{fixture_template, raw, write, Fixture};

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
    fixture_template::<ReadyShape>()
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

fn protected_in(f: &Fixture, store: &[&str]) -> [String; 4] {
    let branches = ["refs/heads/main", "refs/heads/develop", "refs/heads/develop-3.2.x", "refs/heads/candidate-3.2.x"];
    let mut args = store.to_vec();
    args.extend(["for-each-ref", "--format=%(refname) %(objectname)"]);
    args.extend(branches);
    let mut slots = branches.map(|_| String::new());
    for line in text(&raw(&f.git, &args)).lines() {
        let (name, id) = line.split_once(' ').unwrap();
        if let Some(i) = branches.iter().position(|&branch| branch == name) {
            slots[i] = id.to_owned();
        }
    }
    slots
}

pub fn protected(f: &Fixture) -> Vec<String> {
    let mut refs = Vec::from(protected_in(f, &[]));
    for remote in ["origin", "mirror"] {
        let dir = f.root.join(format!("{remote}.git"));
        if dir.exists() {
            refs.extend(protected_in(f, &["--git-dir", dir.to_str().unwrap()]));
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
