use crate::fixture::{delete, error, feature, fixture, set, version, POLICY};
use land::{add_release, LineVersion, PolicyRefusal, ReleaseAsk, ReleaseOutcome};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs, GitRemote, LogOps};

#[test]
fn missing_origin_refuses_before_base_or_remote_reads() {
    let mut f = fixture(Some(POLICY));
    f.refs.origin_branch = "stable".into();
    let log = LogMemory::new(&f.local);
    let before = [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap());
    f.local.fail_once("rev_parse", error());
    f.local.fail_once_after("read_ref", 1, error());
    f.local.fail_once("ls_remote", error());
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::RefMissing { refname: "refs/heads/stable".into() });
    assert_eq!(answer.plan, None);
    assert_eq!(answer.next, None);
    assert_eq!(before, [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap()));
    let records = log.read_valued_log().unwrap();
    assert!(records.records.iter().any(|row| row.record.op_id == answer.op_id
        && row.values.contains(&("release.ending".into(), "refused".into()))));
}

fn missing_base_refuses_before_line_reads(ask: ReleaseAsk) {
    let f = fixture(Some(POLICY));
    delete(&f.local, "refs/heads/develop");
    let log = LogMemory::new(&f.local);
    let before = [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap());
    f.local.fail_once_after("read_ref", 1, error());
    f.local.fail_once("ls_remote", error());
    let answer = add_release(&f.local, &log, &f.refs, &land::AddReleaseRequest { ask, ..feature() }).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::RefMissing { refname: "refs/heads/develop".into() });
    assert_eq!(answer.plan, None);
    assert_eq!(answer.next, None);
    assert_eq!(before, [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap()));
    let records = log.read_valued_log().unwrap();
    assert!(records.records.iter().any(|row| row.record.op_id == answer.op_id
        && row.values.contains(&("release.ending".into(), "refused".into()))));
}

#[test]
fn feature_with_no_base_branch_refuses_before_line_reads() {
    missing_base_refuses_before_line_reads(ReleaseAsk::Feature);
}

#[test]
fn major_with_no_base_branch_refuses_before_line_reads() {
    missing_base_refuses_before_line_reads(ReleaseAsk::Major);
}

#[test]
fn version_never_reads_a_missing_base_branch() {
    let f = fixture(Some(POLICY));
    delete(&f.local, "refs/heads/develop");
    let log = LogMemory::new(&f.local);
    f.local.fail_once("rev_parse", error());
    let answer = add_release(&f.local, &log, &f.refs, &version()).unwrap();
    assert_eq!(answer.outcome, ReleaseOutcome::NoTagForVersion { version: LineVersion { major: 3, minor: 3 } });
    assert!(f.local.rev_parse("refs/heads/develop").is_err());
}

fn refuses_before_branch_reads(policy: Option<&str>, key: Option<&str>, rule: Option<&str>) {
    let f = fixture(policy);
    let log = LogMemory::new(&f.local);
    f.local.fail_once("rev_parse", error());
    f.local.fail_once_after("read_ref", 1, error());
    f.local.fail_once("ls_remote", error());
    let answer = add_release(&f.local, &log, &f.refs, &feature()).unwrap();
    match (key, rule) {
        (None, None) => assert_eq!(answer.outcome, ReleaseOutcome::Policy(PolicyRefusal::NoPolicy { branch: "main".into(), commit: f.policy })),
        (Some(key), Some(rule)) => assert_eq!(answer.outcome, ReleaseOutcome::Policy(PolicyRefusal::BadPolicy { key: key.into(), rule: rule.into() })),
        _ => panic!("invalid case"),
    }
    assert!(f.local.rev_parse("refs/heads/develop").is_err());
    assert!(f.local.read_ref("refs/heads/develop-3.3.x").is_err());
    assert!(f.local.ls_remote("origin", &[]).is_err());
}

#[test]
fn missing_policy_refuses_before_branch_reads() {
    refuses_before_branch_reads(None, None, None);
}

macro_rules! bad_policy {
    ($name:ident, $policy:expr, $key:expr, $rule:expr) => {
        #[test]
        fn $name() { refuses_before_branch_reads(Some(&$policy), Some($key), Some($rule)); }
    };
}

bad_policy!(version_two, POLICY.replacen("version = 1", "version = 2", 1), "version", "must be 1");
bad_policy!(unknown_key, POLICY.replacen("version = 1", "version = 1\nextra = 1", 1), "extra", "is not a policy key");
bad_policy!(missing_minor, POLICY.replacen("develop-{major}.{minor}.x", "develop-{major}.x", 1), "line.branch[0].name", "must hold {major} and {minor}");
bad_policy!(repeated_role, POLICY.replacen("role = \"candidate\"", "role = \"develop\"", 1), "line.branch[1].role", "repeats the role develop");
bad_policy!(missing_remote, POLICY.replace("\"backup\"", "\"missing\""), "publish.remotes", "names missing, a remote this clone does not have");
bad_policy!(invalid_branch_ref, POLICY.replace("develop-{major}.{minor}.x", "develop..{major}.{minor}"), "line.branch[0].name", "does not give a valid ref name");

#[test]
fn no_version_refuses_before_line_reads_and_writes() {
    for (source, content, looked_for) in [
        ("kind = \"tags\"\ntag = \"release-{major}.{minor}.{patch}\"", None, "release-{major}.{minor}.{patch}"),
        ("kind = \"file\"\npath = \"Cargo.toml\"\nkey = \"package.version\"", None, "Cargo.toml:package.version"),
        ("kind = \"file\"\npath = \"Cargo.toml\"\nkey = \"package.version\"", Some("[package]\nname = \"demo\""), "Cargo.toml:package.version"),
        ("kind = \"file\"\npath = \"Cargo.toml\"\nkey = \"package.version\"", Some("[package]\nversion = \"3.2\""), "Cargo.toml:package.version"),
    ] {
        for ask in [ReleaseAsk::Feature, ReleaseAsk::Major] {
            let policy = POLICY.replace("kind = \"tags\"\ntag = \"v{major}.{minor}.{patch}\"", source);
            let f = fixture(Some(&policy));
            let files = content.map(|text| vec![("Cargo.toml".into(), f.local.write_blob(text.as_bytes()).unwrap())]).unwrap_or_default();
            let tree = f.local.tree_of_files(&files).unwrap();
            let base = f.local.commit_tree(&tree, &[], "version base", None, None).unwrap();
            set(&f.local, "refs/heads/develop", &base);
            let before = [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap());
            let labels = f.local.labels();
            let log = LogMemory::new(&f.local);
            f.local.fail_once_after("read_ref", 1, error());
            f.local.fail_once("ls_remote", error());
            let answer = add_release(&f.local, &log, &f.refs, &land::AddReleaseRequest { ask, ..feature() }).unwrap();
            assert_eq!(answer.outcome, ReleaseOutcome::NoVersion { looked_for: looked_for.into(), base: "develop".into(), base_id: base });
            assert!(f.local.read_ref("refs/heads/develop-3.3.x").is_err());
            assert!(f.local.ls_remote("origin", &[]).is_err());
            assert_eq!(before, [&f.local, &f.origin, &f.backup].map(|g| g.list_refs("refs/").unwrap()));
            assert_eq!(labels, f.local.labels());
        }
    }
}
