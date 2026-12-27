// codechi:test zut

use land::{FoundBranch, FoundCopy, FoundLine, LineVersion, ReleaseStore, ReleasesAnswer};
use wuji_types::Oid;

use super::{releases_view_from, LineRoleView, LineView, ReleasesView, StoreIdView};

const POLICY: &str = "1111111111111111111111111111111111111111";
const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn found(role: &str, stores: [(ReleaseStore, Option<&str>, Option<bool>); 2]) -> FoundBranch {
    FoundBranch {
        role: role.to_string(),
        branch: format!("{role}-1.3.x"),
        stores: stores
            .into_iter()
            .map(|(store, id, holds_record)| FoundCopy { store, id: id.map(oid), holds_record })
            .collect(),
    }
}

fn store(store: &str, id: Option<&str>) -> StoreIdView {
    StoreIdView { store: store.to_string(), id: id.map(str::to_string) }
}

#[test]
fn releases_view_from_keeps_the_order_and_full_ids() {
    let origin = || ReleaseStore::Remote("origin".to_string());
    let answer = ReleasesAnswer {
        policy_commit: oid(POLICY),
        lines: vec![
            FoundLine {
                version: LineVersion { major: 1, minor: 3 },
                branches: vec![
                    found("develop", [(ReleaseStore::Local, Some(A), Some(true)), (origin(), Some(A), None)]),
                    found("candidate", [(origin(), Some(B), None), (ReleaseStore::Local, None, None)]),
                ],
                whole: true,
            },
            FoundLine { version: LineVersion { major: 1, minor: 2 }, branches: Vec::new(), whole: false },
        ],
    };
    let expected = ReleasesView {
        policy_commit: "1111111111111111111111111111111111111111".to_string(),
        lines: vec![
            LineView {
                version: "1.3".to_string(),
                whole: true,
                roles: vec![
                    LineRoleView {
                        role: "develop".to_string(),
                        name: "develop-1.3.x".to_string(),
                        stores: vec![
                            store("local", Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")),
                            store("origin", Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")),
                        ],
                    },
                    LineRoleView {
                        role: "candidate".to_string(),
                        name: "candidate-1.3.x".to_string(),
                        stores: vec![
                            store("origin", Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")),
                            store("local", None),
                        ],
                    },
                ],
            },
            LineView { version: "1.2".to_string(), whole: false, roles: Vec::new() },
        ],
    };
    assert_eq!(releases_view_from(&answer), expected);
}
