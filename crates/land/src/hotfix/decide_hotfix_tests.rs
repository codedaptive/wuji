// codechi:test zut

use super::{decide_hotfix, HotfixStep};
use wuji_types::Oid;
use std::cell::Cell;

const O: &str = "1111111111111111111111111111111111111111";
const H: &str = "2222222222222222222222222222222222222222";
const X: &str = "3333333333333333333333333333333333333333";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

type Names = Vec<&'static str>;
type Row = (&'static str, &'static str, Names, Names, Names, HotfixStep, bool);

#[test]
fn decide_hotfix_rows() {
    let rows: Vec<Row> = vec![
        ("repeat", H, vec![O], vec!["proof"], vec!["proof"], HotfixStep::Repeat, false),
        ("other parent", O, vec![X], vec!["proof"], vec![], HotfixStep::NotOnOrigin, false),
        ("merge onto origin", O, vec![O, X], vec!["proof"], vec![], HotfixStep::NotOnOrigin, false),
        ("no parent", O, vec![], vec![], vec![], HotfixStep::NotOnOrigin, false),
        (
            "evidence missing",
            O,
            vec![O],
            vec!["second", "first"],
            vec!["second", "first"],
            HotfixStep::EvidenceMissing { names: names(&["second", "first"]) },
            true,
        ),
        ("empty rule", O, vec![O], vec![], vec![], HotfixStep::Publish, true),
        ("carries every name", O, vec![O], vec!["proof"], vec![], HotfixStep::Publish, true),
    ];
    for (case, origin, parents, rule, lacked, expected, asked) in rows {
        let parents: Vec<Oid> = parents.into_iter().map(oid).collect();
        let rule = names(&rule);
        let called = Cell::new(false);
        let step = decide_hotfix(&oid(origin), &oid(H), &parents, &rule, |_| {
            called.set(true);
            Ok::<_, ()>(names(&lacked))
        });
        assert_eq!(step, Ok(expected), "{case}");
        assert_eq!(called.get(), asked, "{case}: evidence asked");
    }
}

#[test]
fn decide_hotfix_returns_the_evidence_error() {
    let step = decide_hotfix(&oid(O), &oid(H), &[oid(O)], &names(&["proof"]), |_| Err("unreadable"));
    assert_eq!(step, Err("unreadable"));
}
