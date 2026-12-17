// codechi:test rit
//! guard_decide_with_hotfix: every case as data. Guarded refs are refs/heads/main (origin) and
//! refs/heads/integration on remote origin; the evidence ref is EV. Expected verdicts and the tokens each refusal's
//! why must name come from SPEC-land 06's guard_decide_with_hotfix bullet and guard_decide_with_evidence's contract.

use gitio::Oid;
use oplog::RefMove;

use super::{guard_decide_with_hotfix, GuardHook, GuardVerdict, OriginEvidence};
use crate::evidence::{EvidenceRule, HotfixRule};
use crate::LandRefs;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const Z: &str = "0000000000000000000000000000000000000000";
const EV: &str = "refs/wuji/evidence/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/approval";
const MAIN: &str = "refs/heads/main";
const URL: &str = "git@example.com:team/app.git";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove { refname: refname.into(), old: old.map(oid), new: oid(new) }
}

fn read(old: Option<&str>, new: &str, backward: bool, names: &[&str]) -> OriginEvidence {
    OriginEvidence { old: old.map(oid), new: oid(new), backward, names: names.iter().map(|n| n.to_string()).collect() }
}

fn rule(publish: &[&str]) -> Option<EvidenceRule> {
    Some(EvidenceRule { land: vec!["approval".into()], publish: publish.iter().map(|n| n.to_string()).collect() })
}

fn hotfix(names: &[&str]) -> Option<HotfixRule> {
    Some(HotfixRule { names: names.iter().map(|n| n.to_string()).collect() })
}

fn tx(state: &str) -> GuardHook {
    GuardHook::ReferenceTransaction { state: state.into() }
}

fn push(remote: &str, url: &str) -> GuardHook {
    GuardHook::PrePush { remote: remote.into(), url: url.into(), push_urls: Some(vec![URL.into()]) }
}

/// Allow, or Refuse whose why holds every token.
enum Want {
    Allow,
    Refuse(Vec<String>),
}

fn refuse(tokens: &[&str]) -> Want {
    Want::Refuse(tokens.iter().map(|t| t.to_string()).collect())
}

struct Row {
    name: &'static str,
    hook: GuardHook,
    input: String,
    moves: Option<Vec<RefMove>>,
    rule: Option<EvidenceRule>,
    hotfix: Option<HotfixRule>,
    evidence: Vec<OriginEvidence>,
    want: Want,
}

#[rustfmt::skip]
fn rows() -> Vec<Row> {
    let row = |name, hook, input: String, moves, rule, hotfix, evidence, want| Row { name, hook, input, moves, rule, hotfix, evidence, want };
    let proven = rule(&["ccjin-proven"]);
    let fix = hotfix(&["hotfix-proof", "approval"]);
    let main_ab = format!("{A} {B} {MAIN}");
    let main_intent = || Some(vec![mv(MAIN, Some(A), B)]);
    let ev_create = format!("{Z} {C} {EV}");
    let fix_names = || vec![read(Some(A), B, false, &["approval", "hotfix-proof"])];
    vec![
        row("hotfix names stand in for publish names", tx("prepared"), main_ab.clone(), main_intent(),
            proven.clone(), fix.clone(), fix_names(), Want::Allow),
        row("push with hotfix names", push("origin", URL), format!("{MAIN} {B} {MAIN} {A}"), main_intent(),
            proven.clone(), fix.clone(), fix_names(), Want::Allow),
        row("one hotfix name missing too", tx("prepared"), main_ab.clone(), main_intent(), proven.clone(),
            fix.clone(), vec![read(Some(A), B, false, &["hotfix-proof"])], refuse(&[MAIN, B, "ccjin-proven"])),
        row("no hotfix rule", tx("prepared"), main_ab.clone(), main_intent(), proven.clone(), None, fix_names(),
            refuse(&[MAIN, B, "ccjin-proven"])),
        row("no evidence rule with hotfix names", tx("prepared"), main_ab.clone(), main_intent(), None,
            fix.clone(), fix_names(), refuse(&[MAIN, B, "no evidence rule"])),
        row("hotfix item held by one name", tx("prepared"), main_ab.clone(), main_intent(), proven.clone(),
            hotfix(&["hotfix-proof|approval"]), vec![read(Some(A), B, false, &["approval"])], Want::Allow),
        row("hotfix item held by no name", tx("prepared"), main_ab.clone(), main_intent(), proven.clone(),
            hotfix(&["hotfix-proof|approval"]), vec![read(Some(A), B, false, &["docs"])],
            refuse(&[MAIN, B, "ccjin-proven"])),
        row("empty hotfix list", tx("prepared"), main_ab.clone(), main_intent(), proven.clone(), hotfix(&[]),
            vec![read(Some(A), B, false, &[])], Want::Allow),
        row("publish names without hotfix names", tx("prepared"), main_ab.clone(), main_intent(), proven.clone(),
            fix.clone(), vec![read(Some(A), B, false, &["ccjin-proven"])], Want::Allow),
        row("guard_decide refusal passes through", tx("prepared"), main_ab.clone(), None, proven.clone(),
            fix.clone(), fix_names(), refuse(&["only Wuji moves", MAIN])),
        row("evidence creation not listed", tx("prepared"), ev_create, main_intent(), proven.clone(), fix.clone(),
            vec![], refuse(&[EV])),
    ]
}

#[test]
fn guard_decide_with_hotfix_cases() {
    let refs =
        LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let mut failures = Vec::new();
    for r in rows() {
        let got = guard_decide_with_hotfix(
            &r.hook,
            &r.input,
            &refs,
            r.moves.as_deref(),
            r.rule.as_ref(),
            r.hotfix.as_ref(),
            &r.evidence,
        );
        let ok = match (&r.want, &got) {
            (Want::Allow, GuardVerdict::Allow) => true,
            (Want::Refuse(tokens), GuardVerdict::Refuse { why, .. }) => tokens.iter().all(|t| why.contains(t.as_str())),
            _ => false,
        };
        if !ok {
            failures.push(format!("{}: got {got:?}", r.name));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
