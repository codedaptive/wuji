use super::bad_policy::bad_policy;
use super::decode_release_policy::decode_release_policy;
use super::{LineBranch, ReleasePolicy, VersionSource};
use crate::squash::LandRefs;

const BASE: &str = r#"version = 1

[version_source]
kind = "tags"
tag = "v{major}.{minor}.{patch}"

[line]
base = "develop"

[[line.branch]]
role = "develop"
name = "develop-{major}.{minor}.x"

[[line.branch]]
role = "candidate"
name = "candidate-{major}.{minor}.x"

[publish]
remotes = ["origin", "backup"]
"#;

const TAGS: &str = "kind = \"tags\"\ntag = \"v{major}.{minor}.{patch}\"";
const FILE: &str = "kind = \"file\"\npath = \"Cargo.toml\"\nkey = \"package.version\"";
const DEVELOP: &str = "develop-{major}.{minor}.x";
const CANDIDATE: &str = "candidate-{major}.{minor}.x";
const REMOTES: &str = "[\"origin\", \"backup\"]";
const I: &str = "integration";

fn refs(integration: &str) -> LandRefs {
    LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: integration.to_string(),
        remote: "origin".to_string(),
    }
}

fn policy(version_source: VersionSource, develop: &str) -> ReleasePolicy {
    let branch = |role: &str, name: &str| LineBranch { role: role.to_string(), name: name.to_string() };
    ReleasePolicy {
        version_source,
        base: "develop".to_string(),
        branches: vec![branch("develop", develop), branch("candidate", CANDIDATE)],
        remotes: vec!["origin".to_string(), "backup".to_string()],
    }
}

#[test]
fn decode_release_policy_rows() {
    let with = |from: &str, to: &str| BASE.replace(from, to);
    let tags = || VersionSource::Tags { tag: "v{major}.{minor}.{patch}".to_string() };
    let file = VersionSource::File { path: "Cargo.toml".to_string(), key: "package.version".to_string() };
    let bad = |key: &str, rule: &str| Err(bad_policy(key, rule));
    let same_name = "gives the same name as line.branch[0].name";
    let no_branches = with(&format!("\n[[line.branch]]\nrole = \"develop\"\nname = \"{DEVELOP}\"\n"), "")
        .replace(&format!("\n[[line.branch]]\nrole = \"candidate\"\nname = \"{CANDIDATE}\"\n"), "");
    let same_render = with(DEVELOP, "{major}-{minor}-2").replace(CANDIDATE, "{major}-2-{minor}");
    let rows = [
        (BASE.to_string(), I, Ok(policy(tags(), DEVELOP))),
        (with(TAGS, FILE), I, Ok(policy(file, DEVELOP))),
        (with(DEVELOP, "main{major}{minor}"), I, Ok(policy(tags(), "main{major}{minor}"))),
        (with("version = 1", "version = "), I, bad("", "is not valid TOML")),
        (with("version = 1\n", ""), I, bad("version", "is required")),
        (with("version = 1", "version = 2"), I, bad("version", "must be 1")),
        (with("version = 1", "version = \"1\""), I, bad("version", "must be 1")),
        (with("version = 1\n", "version = 1\nextra = 1\n"), I, bad("extra", "is not a policy key")),
        (with(TAGS, "tag = \"v\"\nflavour = 1"), I, bad("version_source.flavour", "is not a policy key")),
        (with("base = \"develop\"", "base = \"develop\"\nbranches = 2"), I, bad("line.branches", "is not a policy key")),
        (with(CANDIDATE, "c-{major}.{minor}\"\nup = \"x"), I, bad("line.branch[1].up", "is not a policy key")),
        (with("remotes = [", "mirror = 1\nremotes = ["), I, bad("publish.mirror", "is not a policy key")),
        (with(TAGS, "tag = \"v\""), I, bad("version_source.kind", "is required")),
        (with(TAGS, "kind = \"tags\""), I, bad("version_source.tag", "is required")),
        (with(TAGS, "kind = \"file\"\npath = \"Cargo.toml\""), I, bad("version_source.key", "is required")),
        (with("base = \"develop\"\n", ""), I, bad("line.base", "is required")),
        (no_branches, I, bad("line.branch", "is required")),
        (with("role = \"candidate\"\n", ""), I, bad("line.branch[1].role", "is required")),
        (with(&format!("\n[publish]\nremotes = {REMOTES}\n"), ""), I, bad("publish.remotes", "is required")),
        (with("kind = \"tags\"", "kind = \"git\""), I, bad("version_source.kind", "must be tags or file")),
        (with(TAGS, &format!("{TAGS}\npath = \"x\"")), I, bad("version_source.path", "is not a policy key")),
        (with(TAGS, &format!("{FILE}\ntag = \"v\"")), I, bad("version_source.tag", "is not a policy key")),
        (with("tag = \"v{major}.{minor}.{patch}\"", "tag = 3"), I, bad("version_source.tag", "must be a string")),
        (with("base = \"develop\"", "base = 1"), I, bad("line.base", "must be a string")),
        (with("role = \"develop\"", "role = 1"), I, bad("line.branch[0].role", "must be a string")),
        (with(REMOTES, "\"origin\""), I, bad("publish.remotes", "must be a list of strings")),
        (with(REMOTES, "[\"origin\", 1]"), I, bad("publish.remotes", "must be a list of strings")),
        (with(REMOTES, "[]"), I, bad("publish.remotes", "must be a non-empty list")),
        (with(DEVELOP, "develop-{major}.x"), I, bad("line.branch[0].name", "must hold {major} and {minor}")),
        (with("role = \"candidate\"", "role = \"develop\""), I, bad("line.branch[1].role", "repeats the role develop")),
        (with(CANDIDATE, DEVELOP), I, bad("line.branch[1].name", same_name)),
        (same_render, I, bad("line.branch[1].name", same_name)),
        (with("base = \"develop\"", "base = \"develop-1.2.x\""), I, bad("line.branch[0].name", "can give develop-1.2.x")),
        (BASE.to_string(), "candidate-9.9.x", bad("line.branch[1].name", "can give candidate-9.9.x")),
    ];
    for (text, integration, expected) in rows {
        assert_eq!(decode_release_policy(&text, &refs(integration)), expected, "{text}");
    }
    let mut origin_refs = refs(I);
    origin_refs.origin_branch = "release-5.6.x".into();
    assert_eq!(
        decode_release_policy(&with(DEVELOP, "release-{major}.{minor}.x"), &origin_refs),
        bad("line.branch[0].name", "can give release-5.6.x")
    );
}
