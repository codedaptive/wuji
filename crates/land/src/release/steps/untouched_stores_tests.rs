use wuji_types::Oid;

use super::untouched_stores;
use crate::release::plan::{LineRead, ReleaseStore, StoreRead, StoreWrite};

#[test]
fn untouched_stores_distinguish_complete_stores_from_stores_left_to_write() {
    use StoreWrite::{NotReached, NothingToWrite};
    let remotes = ["origin".to_string(), "backup".to_string()];
    let a = Some(Oid::parse(&"a".repeat(40)).unwrap());
    let b = Some(Oid::parse(&"b".repeat(40)).unwrap());
    let read = LineRead {
        stores: vec![
            StoreRead { store: ReleaseStore::Local, ids: vec![None, None] },
            StoreRead { store: ReleaseStore::Remote("origin".into()), ids: vec![None, b.clone()] },
            StoreRead { store: ReleaseStore::Remote("backup".into()), ids: vec![a, b] },
        ],
    };
    let rows = [
        ("stopped before the line read", None, [NotReached, NotReached, NotReached]),
        ("absent, partial, complete", Some(&read), [NotReached, NotReached, NothingToWrite]),
    ];
    for (name, line, want) in rows {
        let got = untouched_stores(&remotes, line).into_iter().map(|store| store.write).collect::<Vec<_>>();
        assert_eq!(got, want, "{name}");
    }
}
