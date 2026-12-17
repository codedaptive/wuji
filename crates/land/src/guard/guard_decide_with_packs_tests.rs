// codechi:test rit
//! guard_decide_with_packs: every case as data. Guarded refs are refs/heads/main (origin) and refs/heads/integration
//! on remote origin; the evidence ref is EV. Expected verdicts and the ref each refusal's why must name come from
//! guard_decide_with_packs's contract (SPEC-land 06 "A pack of the refs").

use gitio::Oid;

use super::{guard_decide_with_hotfix, guard_decide_with_packs, GuardHook, GuardVerdict, OriginEvidence, RefFacts};
use crate::evidence::EvidenceRule;
use crate::LandRefs;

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

fn rule(publish: &[&str]) -> Option<EvidenceRule> {
    Some(EvidenceRule { land: vec!["approval".into()], publish: publish.iter().map(|n| n.to_string()).collect() })
}

fn tx() -> GuardHook {
    GuardHook::ReferenceTransaction { state: "prepared".into() }
}

/// Which public function decides the row.
enum Via {
    Packs,
    Hotfix,
}

/// Allow, or Refuse whose why names the ref.
enum Want {
    Allow,
    Refuse(&'static str),
}

struct Row {
    name: String,
    hook: GuardHook,
    input: String,
    rule: Option<EvidenceRule>,
    evidence: Vec<OriginEvidence>,
    packs: Vec<RefFacts>,
    via: Via,
    want: Want,
}

fn row(name: impl Into<String>, input: String, packs: Vec<RefFacts>, want: Want) -> Row {
    let name = name.into();
    Row { name, hook: tx(), input, rule: rule(&["ccjin-proven"]), evidence: vec![], packs, via: Via::Packs, want }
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
        Row { rule: None, ..row("origin pack create, no rule", main_create.clone(), main_facts(), Want::Allow) },
        row("origin pack create, rule set, no evidence read", main_create.clone(), main_facts(), Want::Allow),
        row("create to another value than resolved", format!("{Z} {B} {MAIN}"), main_facts(), Want::Refuse(MAIN)),
        row("a move is never a pack", format!("{A} {B} {MAIN}"), vec![facts(MAIN, Some(B), Some(A))],
            Want::Refuse(MAIN)),
        row("both zero", format!("{Z} {Z} {MAIN}"), vec![facts(MAIN, Some(A), Some(A))], Want::Refuse(MAIN)),
        row("pack create with an unlisted origin move", format!("{main_create}\n{A} {B} {MAIN}"), main_facts(),
            Want::Refuse(MAIN)),
        Row {
            hook: GuardHook::PrePush { remote: "origin".into(), url: URL.into(), push_urls: Some(vec![URL.into()]) },
            ..row("pre-push never consults packs", format!("{MAIN} {A} {MAIN} {Z}"), main_facts(), Want::Refuse(MAIN))
        },
        Row {
            via: Via::Hotfix,
            ..row("hotfix fails closed without packs", main_create, main_facts(), Want::Refuse(MAIN))
        },
    ]);
    rows
}

#[test]
fn guard_decide_with_packs_cases() {
    let refs =
        LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let mut failures = Vec::new();
    for r in rows() {
        let got = match r.via {
            Via::Packs => {
                guard_decide_with_packs(&r.hook, &r.input, &refs, None, r.rule.as_ref(), None, &r.evidence, &r.packs)
            }
            Via::Hotfix => guard_decide_with_hotfix(&r.hook, &r.input, &refs, None, r.rule.as_ref(), None, &r.evidence),
        };
        let ok = match (&r.want, &got) {
            (Want::Allow, GuardVerdict::Allow) => true,
            (Want::Refuse(refname), GuardVerdict::Refuse { why, .. }) => why.contains(refname),
            _ => false,
        };
        if !ok {
            failures.push(format!("{}: got {got:?}", r.name));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
