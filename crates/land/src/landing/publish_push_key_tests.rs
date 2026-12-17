// codechi:test rit
//! publish_push_key: the key as data, with literal ids and literal keys, for two remotes and branches and an absent
//! old value.

use super::publish_push_key;
use crate::squash::LandRefs;
use gitio::Oid;

/// (remote, origin branch, old (None: absent), new, key)
type Row = (&'static str, &'static str, Option<&'static str>, &'static str, &'static str);

#[test]
fn publish_push_key_rows() {
    let rows: Vec<Row> = vec![
        (
            "origin",
            "main",
            Some("1111111111111111111111111111111111111111"),
            "2222222222222222222222222222222222222222",
            "publish-push:origin:refs/heads/main:1111111111111111111111111111111111111111:\
             2222222222222222222222222222222222222222",
        ),
        (
            "upstream",
            "release/2",
            Some("3333333333333333333333333333333333333333"),
            "4444444444444444444444444444444444444444",
            "publish-push:upstream:refs/heads/release/2:3333333333333333333333333333333333333333:\
             4444444444444444444444444444444444444444",
        ),
        (
            "origin",
            "main",
            None,
            "2222222222222222222222222222222222222222",
            "publish-push:origin:refs/heads/main:absent:2222222222222222222222222222222222222222",
        ),
    ];
    for (remote, branch, old, new, key) in rows {
        let refs = LandRefs {
            origin_branch: branch.to_string(),
            integration_branch: "integration".to_string(),
            remote: remote.to_string(),
        };
        let (old, new) = (old.map(|old| Oid::parse(old).unwrap()), Oid::parse(new).unwrap());
        assert_eq!(publish_push_key(&refs, old.as_ref(), &new), key, "{remote} {branch}");
    }
}
