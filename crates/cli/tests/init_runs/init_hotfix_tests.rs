// codechi:test rit
use std::fs;

use crate::{json, support::Fixture};
use wuji_api::GitRepo;

fn init_hotfix(rule: &[&str], expected: &str) {
    let f = Fixture::new();
    let mut args = vec!["--json", "--actor", "test", "init", "--", "--replace", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub"];
    args.extend_from_slice(rule);
    json::read(f.command(f.git.repo(), &args).output().unwrap(), "init", 0);
    let config = fs::read_to_string(f.common.join("wuji/config.json")).unwrap();
    assert!(config.contains(expected), "{config}");
}

#[test]
fn init_hotfix_repeatable_names() {
    init_hotfix(
        &["--require-publish", "proof", "--require-hotfix", "security", "--require-hotfix", "tests"],
        "\"hotfix\":[\"security\",\"tests\"]",
    );
}

#[test]
fn init_hotfix_require_none() {
    init_hotfix(&["--require-none"], "\"hotfix\":[]");
}
