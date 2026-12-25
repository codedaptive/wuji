use super::decode_release_policy::decode_release_policy;
use super::release_sample::release_sample;
use super::{LineBranch, ReleasePolicy, VersionSource};
use crate::squash::LandRefs;

#[test]
fn release_sample_rows() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    };
    let branch = |role: &str, name: &str| LineBranch { role: role.to_string(), name: name.to_string() };
    let policy = |branches| ReleasePolicy {
        version_source: VersionSource::Tags { tag: "v{major}.{minor}.{patch}".to_string() },
        base: "develop".to_string(),
        branches,
        remotes: vec!["origin".to_string()],
    };
    let develop = branch("develop", "develop-{major}.{minor}.x");
    let candidate = branch("candidate", "candidate-{major}.{minor}.x");
    let rows = [
        ("develop-candidate", Some(policy(vec![develop.clone(), candidate]))),
        ("develop-only", Some(policy(vec![develop]))),
        ("develop", None),
        ("", None),
    ];
    for (name, expected) in rows {
        let decoded = release_sample(name).map(|text| decode_release_policy(text, &refs));
        assert_eq!(decoded, expected.map(Ok), "{name}");
    }
}
