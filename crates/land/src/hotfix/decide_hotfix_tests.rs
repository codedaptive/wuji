//! decide_hotfix: the read decisions of SPEC-land 11 as data, with literal ids: the repeat, not on origin (a different
//! parent, a merge, no parent), no rule, evidence missing in rule order, an empty rule, and publish. Each row also says
//! whether the hotfix's evidence was asked for, since the earlier answers read nothing further.

use super::{decide_hotfix, HotfixStep};
use gitio::Oid;
use std::cell::Cell;

const O: &str = "1111111111111111111111111111111111111111";
const H: &str = "2222222222222222222222222222222222222222";
const X: &str = "3333333333333333333333333333333333333333";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

/// (case, origin, parents, rule names, names the hotfix lacks, expected step, evidence asked)
type Names = Vec<&'static str>;
type Row = (&'static str, &'static str, Names, Option<Names>, Names, HotfixStep, bool);

#[test]
fn decide_hotfix_rows() {
    let rows: Vec<Row> = vec![
        ("repeat", H, vec![O], Some(vec!["proof"]), vec!["proof"], HotfixStep::Repeat, false),
        ("repeat with no rule", H, vec![O], None, vec![], HotfixStep::Repeat, false),
        ("other parent", O, vec![X], Some(vec!["proof"]), vec![], HotfixStep::NotOnOrigin, false),
        ("merge onto origin", O, vec![O, X], Some(vec!["proof"]), vec![], HotfixStep::NotOnOrigin, false),
        ("no parent", O, vec![], None, vec![], HotfixStep::NotOnOrigin, false),
        ("no rule", O, vec![O], None, vec![], HotfixStep::NoRule, false),
        (
            "evidence missing",
            O,
            vec![O],
            Some(vec!["second", "first"]),
            vec!["second", "first"],
            HotfixStep::EvidenceMissing { names: names(&["second", "first"]) },
            true,
        ),
        ("empty rule", O, vec![O], Some(vec![]), vec![], HotfixStep::Publish, true),
        ("carries every name", O, vec![O], Some(vec!["proof"]), vec![], HotfixStep::Publish, true),
    ];
    for (case, origin, parents, rule, lacked, expected, asked) in rows {
        let parents: Vec<Oid> = parents.into_iter().map(oid).collect();
        let rule = rule.map(|list| names(&list));
        let called = Cell::new(false);
        let step = decide_hotfix(&oid(origin), &oid(H), &parents, rule.as_deref(), |_| {
            called.set(true);
            Ok::<_, ()>(names(&lacked))
        });
        assert_eq!(step, Ok(expected), "{case}");
        assert_eq!(called.get(), asked, "{case}: evidence asked");
    }
}

#[test]
fn decide_hotfix_returns_the_evidence_error() {
    let step = decide_hotfix(&oid(O), &oid(H), &[oid(O)], Some(&names(&["proof"])), |_| Err("unreadable"));
    assert_eq!(step, Err("unreadable"));
}
