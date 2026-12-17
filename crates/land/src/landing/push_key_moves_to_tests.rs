// codechi:test rit
//! push_key_moves_to: matching and non-matching keys as rows, with literal ids and literal keys.

use super::push_key_moves_to;
use crate::squash::LandRefs;
use gitio::Oid;

const NEW: &str = "2222222222222222222222222222222222222222";

#[test]
fn push_key_moves_to_rows() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    };
    let new = Oid::parse(NEW).unwrap();
    let rows = [
        (
            "old at expected",
            "publish-push:origin:refs/heads/main:1111111111111111111111111111111111111111:\
             2222222222222222222222222222222222222222",
            true,
        ),
        (
            "old at a found remote",
            "publish-push:origin:refs/heads/main:3333333333333333333333333333333333333333:\
             2222222222222222222222222222222222222222",
            true,
        ),
        ("old absent", "publish-push:origin:refs/heads/main:absent:2222222222222222222222222222222222222222", true),
        (
            "another remote",
            "publish-push:upstream:refs/heads/main:1111111111111111111111111111111111111111:\
             2222222222222222222222222222222222222222",
            false,
        ),
        (
            "another branch",
            "publish-push:origin:refs/heads/release:1111111111111111111111111111111111111111:\
             2222222222222222222222222222222222222222",
            false,
        ),
        (
            "another new",
            "publish-push:origin:refs/heads/main:1111111111111111111111111111111111111111:\
             4444444444444444444444444444444444444444",
            false,
        ),
        (
            "a hotfix's push to another commit",
            "publish-push:origin:refs/heads/main:2222222222222222222222222222222222222222:\
             5555555555555555555555555555555555555555",
            false,
        ),
        ("old not an id", "publish-push:origin:refs/heads/main:nothing:2222222222222222222222222222222222222222", false),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter_map(|(name, key, answer)| {
            let actual = push_key_moves_to(&refs, key, &new);
            (actual != answer).then(|| format!("{name}: expected {answer}, got {actual}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
