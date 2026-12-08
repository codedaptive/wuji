//! publish_push_key: the key as data, with literal ids and literal keys, for two remotes and branches.

use super::publish_push_key;
use crate::squash::LandRefs;
use gitio::Oid;

/// (remote, origin branch, expected, new, key)
type Row = (&'static str, &'static str, &'static str, &'static str, &'static str);

#[test]
fn publish_push_key_rows() {
    let rows: Vec<Row> = vec![
        (
            "origin",
            "main",
            "1111111111111111111111111111111111111111",
            "2222222222222222222222222222222222222222",
            "publish-push:origin:refs/heads/main:1111111111111111111111111111111111111111:\
             2222222222222222222222222222222222222222",
        ),
        (
            "upstream",
            "release/2",
            "3333333333333333333333333333333333333333",
            "4444444444444444444444444444444444444444",
            "publish-push:upstream:refs/heads/release/2:3333333333333333333333333333333333333333:\
             4444444444444444444444444444444444444444",
        ),
    ];
    for (remote, branch, expected, new, key) in rows {
        let refs = LandRefs {
            origin_branch: branch.to_string(),
            integration_branch: "integration".to_string(),
            remote: remote.to_string(),
        };
        let (expected, new) = (Oid::parse(expected).unwrap(), Oid::parse(new).unwrap());
        assert_eq!(publish_push_key(&refs, &expected, &new), key, "{remote} {branch}");
    }
}
