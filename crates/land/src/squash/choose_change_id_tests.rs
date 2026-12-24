// codechi:test zut
use super::{choose_change_id, PriorSquash};
use wuji_types::{ChangeId, CommitInfo, Oid, Person};
fn prior(with_id: bool, in_origin: bool) -> PriorSquash {
    let oid = |hex: &str| Oid::parse(hex).unwrap();
    PriorSquash {
        commit: oid("1111111111111111111111111111111111111111"),
        info: CommitInfo {
            tree: oid("2222222222222222222222222222222222222222"),
            parents: vec![oid("3333333333333333333333333333333333333333")],
            author: Person { name: "A".to_string(), email: "a@x".to_string(), date: None },
            message: "land: 1 requests\n".to_string(),
        },
        change_id: with_id.then(|| ChangeId::parse("zzzzyyyyxxxxwwwwvvvvuuuuttttssss").unwrap()),
        in_origin,
    }
}

#[test]
fn choose_change_id_preserves_only_an_unlanded_id() {
    let rows = [
        (None, None),
        (Some(prior(true, true)), None),
        (Some(prior(true, false)), Some("zzzzyyyyxxxxwwwwvvvvuuuuttttssss")),
        (Some(prior(false, false)), None),
    ];
    for (prior, expected) in rows {
        assert_eq!(choose_change_id(prior.as_ref()), expected.map(|id| ChangeId::parse(id).unwrap()));
    }
}
