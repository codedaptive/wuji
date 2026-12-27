// codechi:test zut

use land::{AddReleaseRequest, LineVersion, ReleaseAsk};

use super::{request_from_words, AddReleaseWords};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const POLICY: &str = "1111111111111111111111111111111111111111";

fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(role, rev)| (role.to_string(), rev.to_string())).collect()
}

#[test]
fn request_from_words_carries_each_ask_and_word() {
    let rows: [(&str, AddReleaseWords, AddReleaseRequest); 3] = [
        (
            "feature with no other word",
            AddReleaseWords {
                ask: ReleaseAsk::Feature,
                from: None,
                role_froms: Vec::new(),
                policy_at: None,
                dry_run: false,
            },
            AddReleaseRequest {
                ask: land::ReleaseAsk::Feature,
                from: None,
                from_roles: Vec::new(),
                policy_at: None,
                dry_run: false,
                actor: "bob".to_string(),
            },
        ),
        (
            "major from one revision as a dry run",
            AddReleaseWords {
                ask: ReleaseAsk::Major,
                from: Some("develop~2".to_string()),
                role_froms: Vec::new(),
                policy_at: None,
                dry_run: true,
            },
            AddReleaseRequest {
                ask: land::ReleaseAsk::Major,
                from: Some("develop~2".to_string()),
                from_roles: Vec::new(),
                policy_at: None,
                dry_run: true,
                actor: "bob".to_string(),
            },
        ),
        (
            "version with a bare from, a start per role and a policy commit",
            AddReleaseWords {
                ask: ReleaseAsk::Version(LineVersion { major: 3, minor: 2 }),
                from: Some("v3.2.0".to_string()),
                role_froms: pairs(&[("develop", A), ("candidate", B)]),
                policy_at: Some(POLICY.to_string()),
                dry_run: false,
            },
            AddReleaseRequest {
                ask: land::ReleaseAsk::Version(LineVersion { major: 3, minor: 2 }),
                from: Some("v3.2.0".to_string()),
                from_roles: vec![
                    ("develop".to_string(), "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string()),
                    ("candidate".to_string(), "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_string()),
                ],
                policy_at: Some("1111111111111111111111111111111111111111".to_string()),
                dry_run: false,
                actor: "bob".to_string(),
            },
        ),
    ];
    for (case, words, expected) in rows {
        assert_eq!(request_from_words(words, "bob"), expected, "{case}");
    }
}
