use git_memory::GitMemory;
use land::{AddReleaseRequest, LineVersion, ReleaseAsk};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{GitError, LandRefs, Oid, RefUpdate, UpdateRefsOutcome};

pub const POLICY: &str = r#"version = 1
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
pub const DEVELOP: &str = "refs/heads/develop-3.3.x";
pub const CANDIDATE: &str = "refs/heads/candidate-3.3.x";

pub struct Fixture {
    pub local: GitMemory,
    pub origin: GitMemory,
    pub backup: GitMemory,
    pub refs: LandRefs,
    pub base: Oid,
    pub policy: Oid,
}

pub fn commit(git: &GitMemory, policy: Option<&str>, parents: &[Oid], message: &str) -> Oid {
    let files = policy.map(|text| vec![(".wuji/release.toml".into(), git.write_blob(text.as_bytes()).unwrap())]).unwrap_or_default();
    let tree = git.tree_of_files(&files).unwrap();
    if let Some((_, blob)) = files.first() {
        assert_eq!(git.tree_entry(&tree, std::path::Path::new(".wuji/release.toml")).unwrap(), Some(blob.clone()));
    }
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

pub fn set(git: &GitMemory, name: &str, id: &Oid) {
    let old = git.read_ref(name).unwrap();
    assert_eq!(git.update_refs(&[RefUpdate { refname: name.into(), old, new: id.clone() }]).unwrap(), UpdateRefsOutcome::Updated);
}

pub fn delete(git: &GitMemory, name: &str) {
    let old = git.read_ref(name).unwrap();
    let new = Oid::parse(&"0".repeat(40)).unwrap();
    assert_eq!(git.update_refs(&[RefUpdate { refname: name.into(), old, new }]).unwrap(), UpdateRefsOutcome::Updated);
    assert_eq!(git.read_ref(name).unwrap(), None);
}

pub fn fixture(policy: Option<&str>) -> Fixture {
    let local = GitMemory::new("/memory/local");
    let origin = GitMemory::new("/memory/origin");
    let backup = GitMemory::new("/memory/backup");
    local.add_remote("origin", &origin);
    local.add_remote("backup", &backup);
    let base = commit(&local, None, &[], "base");
    assert_eq!(commit(&origin, None, &[], "base"), base);
    assert_eq!(commit(&backup, None, &[], "base"), base);
    let policy = commit(&local, policy, &[], "policy");
    set(&local, "refs/heads/main", &policy);
    set(&local, "refs/heads/develop", &base);
    set(&local, "refs/tags/v3.2.4", &base);
    Fixture { local, origin, backup, refs: LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }, base, policy }
}

pub fn feature() -> AddReleaseRequest {
    AddReleaseRequest { ask: ReleaseAsk::Feature, from: None, from_roles: vec![], policy_at: None, dry_run: false, actor: "frey".into() }
}

pub fn version() -> AddReleaseRequest {
    AddReleaseRequest { ask: ReleaseAsk::Version(LineVersion { major: 3, minor: 3 }), ..feature() }
}

pub fn pinned(develop: &Oid, candidate: &Oid, policy: &Oid) -> AddReleaseRequest {
    AddReleaseRequest { from_roles: vec![("develop".into(), develop.to_string()), ("candidate".into(), candidate.to_string())], policy_at: Some(policy.to_string()), ..version() }
}

pub fn error() -> GitError {
    GitError::refusal(vec![], "first stderr line\nsecond stderr line")
}

pub fn unreachable() -> GitError {
    GitError { args: vec![], code: Some(128), stderr: "fatal: Could not read from remote repository.\n".into() }
}
