use crate::fixture::{answer, command, commit_policy, local, policy, remote, remote_ref, CANDIDATE, DEVELOP};
use crate::support::{raw, Fixture};

#[test]
fn missing_policy_refuses_without_changing_branches() {
    let f = Fixture::new();
    let main = local(&f, "refs/heads/main");
    let report = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 2, "no-release-policy");
    assert!(report["next"].as_str().unwrap().contains("--sample develop-candidate"));
    assert_eq!(local(&f, "refs/heads/main"), main);
    assert_eq!(local(&f, DEVELOP), "");
    assert_eq!(local(&f, CANDIDATE), "");
}

#[test]
fn bad_policy_names_the_invalid_key_without_creating_branches() {
    let f = Fixture::new();
    remote(&f, "origin");
    commit_policy(&f, &policy("\"origin\"").replace("version = 1", "version = 2"));
    let main = local(&f, "refs/heads/main");
    let report = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 2, "bad-release-policy");
    assert_eq!(report["lines"], serde_json::json!([".wuji/release.toml breaks a rule at version: must be 1"]));
    assert_eq!(report["next"], "fix version in .wuji/release.toml, commit it, then repeat");
    assert_eq!(local(&f, "refs/heads/main"), main);
    assert_eq!(local(&f, DEVELOP), "");
    assert_eq!(local(&f, CANDIDATE), "");
}

#[test]
fn releases_without_policy_refuses_without_writes() {
    let f = Fixture::new();
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let objects = raw(&f.git, &["cat-file", "--batch-all-objects", "--batch-check=%(objectname)"]);
    answer(command(&f, &["releases", "--actor", "test", "--json"]), "releases", 2, "no-release-policy");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(raw(&f.git, &["cat-file", "--batch-all-objects", "--batch-check=%(objectname)"]), objects);
}

#[test]
fn releases_without_origin_refuses_before_reading() {
    let f = Fixture::new();
    raw(&f.git, &["checkout", "-qb", "other"]);
    raw(&f.git, &["update-ref", "-d", "refs/heads/main"]);
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let report = answer(command(&f, &["releases", "--actor", "test", "--json"]), "releases", 3, "refused");
    assert_eq!(report["lines"], serde_json::json!(["refs/heads/main does not exist; nothing was read or written"]));
    assert_eq!(report["next"], "create refs/heads/main, then repeat");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
}

#[test]
fn feature_without_base_refuses_without_creating_a_line() {
    let f = Fixture::new();
    remote(&f, "origin");
    commit_policy(&f, &policy("\"origin\""));
    let report = answer(command(&f, &["add-release", "--feature", "--actor", "test", "--json"]), "add-release", 3, "refused");
    assert_eq!(report["lines"], serde_json::json!(["refs/heads/develop does not exist; no line branch was read and nothing was written"]));
    assert_eq!(report["next"], "create refs/heads/develop, or use --version <X.Y> --from <rev>, then repeat");
    for branch in [DEVELOP, CANDIDATE] {
        assert_eq!(local(&f, branch), "");
        assert_eq!(remote_ref(&f, "origin", branch), "");
    }
}

#[test]
fn sample_runs_outside_a_repository() {
    let f = Fixture::new();
    let output = f.command(&f.root, &["add-release", "--sample", "develop-candidate"]).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let policy = String::from_utf8(output.stdout).unwrap();
    assert!(policy.lines().any(|line| line.trim() == "role = \"develop\""));
    assert!(policy.lines().any(|line| line.trim() == "role = \"candidate\""));
}

#[test]
fn unknown_sample_is_usage_outside_a_repository() {
    let f = Fixture::new();
    let output = f.command(&f.root, &["add-release", "--sample", "nosuch"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("nosuch"));
}
