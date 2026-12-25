// codechi:test rit
//! needs_rule: the config's rule is needed unless every origin line is a pack's create (SPEC-land 06, "A pack of
//! the refs"). Origin is refs/heads/main; expected values are literals from needs_rule's contract.

use land::{OriginEvidence, RefFacts};
use wuji_types::Oid;

use super::needs_rule::needs_rule;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const ORIGIN: &str = "refs/heads/main";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn entry(old: Option<&str>, new: &str) -> OriginEvidence {
    OriginEvidence { old: old.map(oid), new: oid(new), backward: false, names: Vec::new() }
}

fn facts(refname: &str, resolved: Option<&str>) -> RefFacts {
    RefFacts { refname: refname.into(), resolved: resolved.map(oid), packed: None }
}

#[test]
fn needs_rule_unless_every_origin_line_is_a_packs_create() {
    let rows: Vec<(&str, Vec<OriginEvidence>, Vec<RefFacts>, bool)> = vec![
        ("empty evidence", vec![], vec![facts(ORIGIN, Some(A))], false),
        ("a forward move", vec![entry(Some(A), B)], vec![facts(ORIGIN, Some(B))], true),
        ("a create resolved to new", vec![entry(None, A)], vec![facts(ORIGIN, Some(A))], false),
        ("a create resolved elsewhere", vec![entry(None, A)], vec![facts(ORIGIN, Some(B))], true),
        ("a create resolved to none", vec![entry(None, A)], vec![facts(ORIGIN, None)], true),
        ("a create, facts for another ref", vec![entry(None, A)], vec![facts("refs/heads/other", Some(A))], true),
        ("first origin facts win", vec![entry(None, A)], vec![facts(ORIGIN, Some(B)), facts(ORIGIN, Some(A))], true),
        ("a pack create and a real move", vec![entry(None, A), entry(Some(A), B)], vec![facts(ORIGIN, Some(A))], true),
    ];
    for (name, evidence, packs, expected) in rows {
        assert_eq!(needs_rule(&evidence, &packs, ORIGIN), expected, "{name}");
    }
}
