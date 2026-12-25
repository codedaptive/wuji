// codechi:test zut
use crate::{LandRefs, Oid, RefMove};

use super::{guard_decide_with_packs, GuardHook, GuardVerdict, RefFacts};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const Z: &str = "0000000000000000000000000000000000000000";
const EV: &str = "refs/wuji/evidence/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/approval";
const MAIN: &str = "refs/heads/main";
const INTEG: &str = "refs/heads/integration";
const OTHER: &str = "refs/heads/other";
const URL: &str = "git@example.com:team/app.git";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn facts(refname: &str, resolved: Option<&str>, packed: Option<&str>) -> RefFacts {
    RefFacts { refname: refname.into(), resolved: resolved.map(oid), packed: packed.map(oid) }
}

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove { refname: refname.into(), old: old.map(oid), new: oid(new) }
}

fn land_refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn tx() -> GuardHook {
    GuardHook::ReferenceTransaction { state: "prepared".into() }
}

fn push() -> GuardHook {
    GuardHook::PrePush { remote: "origin".into(), url: URL.into(), push_urls: Some(vec![URL.into()]) }
}

enum Want {
    Allow,
    Refuse(&'static str),
}

struct Row {
    name: String,
    hook: GuardHook,
    input: String,
    packs: Vec<RefFacts>,
    want: Want,
}

fn row(name: impl Into<String>, input: String, packs: Vec<RefFacts>, want: Want) -> Row {
    Row { name: name.into(), hook: tx(), input, packs, want }
}

#[rustfmt::skip]
fn rows() -> Vec<Row> {
    let mut rows = Vec::new();
    for r in [MAIN, INTEG, EV] {
        let create = format!("{Z} {A} {r}");
        let delete = format!("{A} {Z} {r}");
        rows.extend([
            row(format!("{r}: pack create"), create.clone(), vec![facts(r, Some(A), None)], Want::Allow),
            row(format!("{r}: pack delete"), delete.clone(), vec![facts(r, None, Some(A))], Want::Allow),
            row(format!("{r}: create resolving elsewhere"), create.clone(), vec![facts(r, Some(B), None)],
                Want::Refuse(r)),
            row(format!("{r}: create with no facts"), create.clone(), vec![], Want::Refuse(r)),
            row(format!("{r}: delete not packed"), delete.clone(), vec![facts(r, Some(A), None)], Want::Refuse(r)),
            row(format!("{r}: delete packed elsewhere"), delete, vec![facts(r, Some(A), Some(B))], Want::Refuse(r)),
            row(format!("{r}: facts for another ref only"), create, vec![facts(OTHER, Some(A), Some(A))],
                Want::Refuse(r)),
        ]);
    }
    let main_create = format!("{Z} {A} {MAIN}");
    let main_facts = || vec![facts(MAIN, Some(A), None)];
    rows.extend([
        row("origin pack create", main_create.clone(), main_facts(), Want::Allow),
        row("create to another value than resolved", format!("{Z} {B} {MAIN}"), main_facts(), Want::Refuse(MAIN)),
        row("a move is never a pack", format!("{A} {B} {MAIN}"), vec![facts(MAIN, Some(B), Some(A))],
            Want::Refuse(MAIN)),
        row("both zero", format!("{Z} {Z} {MAIN}"), vec![facts(MAIN, Some(A), Some(A))], Want::Refuse(MAIN)),
        row("pack create with an unlisted origin move", format!("{main_create}\n{A} {B} {MAIN}"), main_facts(),
            Want::Refuse(MAIN)),
        Row {
            hook: push(),
            ..row("pre-push never consults packs", format!("{MAIN} {A} {MAIN} {Z}"), main_facts(), Want::Refuse(MAIN))
        },
    ]);
    rows
}

#[test]
fn guard_decide_with_packs_cases() {
    let refs = land_refs();
    let mut failures = Vec::new();
    for r in rows() {
        let got = guard_decide_with_packs(&r.hook, &r.input, &refs, &[], None, &r.packs);
        let ok = match (&r.want, &got) {
            (Want::Allow, GuardVerdict::Allow) => true,
            (Want::Refuse(refname), GuardVerdict::Refuse { why, next, .. }) => {
                why.contains(refname) && next.contains("ccwuji join")
            }
            _ => false,
        };
        if !ok {
            failures.push(format!("{}: got {got:?}", r.name));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn guard_decide_with_packs_origin_forward_under_intent_is_allowed() {
    let refs = land_refs();
    let moves = [mv(MAIN, Some(A), B)];
    let mut failures = Vec::new();
    for (name, hook, input) in [
        ("transaction", tx(), format!("{A} {B} {MAIN}")),
        ("push", push(), format!("{MAIN} {B} {MAIN} {A}")),
    ] {
        let got = guard_decide_with_packs(&hook, &input, &refs, &[], Some(&moves), &[]);
        if got != GuardVerdict::Allow {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
