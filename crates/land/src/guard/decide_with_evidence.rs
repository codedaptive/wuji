//! decide_with_evidence: the one body of guard_decide_with_evidence and guard_decide_with_hotfix, which differ only
//! in the hotfix rule they pass. guard_decide_with_evidence_tests and guard_decide_with_hotfix_tests cover it.

use gitio::Oid;
use oplog::RefMove;

use super::guard_owner::GUARD_OWNER;
use super::hook_line::HookLine;
use super::hook_lines::hook_lines;
use super::hook_value::HookValue;
use super::intended::intended;
use super::is_zero::is_zero;
use super::{guard_decide, GuardHook, GuardVerdict, OriginEvidence};
use crate::evidence::{evidence_items_text, missing_items, EvidenceRule, HotfixRule};
use crate::LandRefs;

const NEXT: &str =
    "record the evidence with `ccwuji evidence add <name> <commit>` once it is proven, or ask for a landing";

/// Pure. guard_decide first, then the evidence checks as guard_decide_with_evidence documents them, except that an
/// origin line missing `rule.publish` items passes when `hotfix` is set and its entry holds every hotfix item.
pub(super) fn decide_with_evidence(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    op_moves: Option<&[RefMove]>,
    rule: Option<&EvidenceRule>,
    hotfix: Option<&HotfixRule>,
    evidence: &[OriginEvidence],
) -> GuardVerdict {
    if let refused @ GuardVerdict::Refuse { .. } = guard_decide(hook, input, refs, op_moves) {
        return refused;
    }
    let origin = format!("refs/heads/{}", refs.origin_branch);
    let check = Check { origin: &origin, moves: op_moves, rule, hotfix, evidence };
    match hook_lines(hook, input, refs).iter().find_map(|line| check.refusal(line)) {
        None => GuardVerdict::Allow,
        Some(why) => GuardVerdict::Refuse { why, owner: GUARD_OWNER.to_string(), next: NEXT.to_string() },
    }
}

/// What one hook run's lines are checked against.
struct Check<'a> {
    origin: &'a str,
    moves: Option<&'a [RefMove]>,
    rule: Option<&'a EvidenceRule>,
    hotfix: Option<&'a HotfixRule>,
    evidence: &'a [OriginEvidence],
}

impl Check<'_> {
    /// The refusal's why for one line, or None when it may pass.
    fn refusal(&self, line: &HookLine) -> Option<String> {
        let refname = line.refname;
        if refname.starts_with("refs/wuji/evidence/") {
            return (!self.evidence_creation(line))
                .then(|| format!("only Wuji creates {refname}; an evidence record is never moved or deleted"));
        }
        match (&line.old, &line.new) {
            (HookValue::Oid(old), HookValue::Oid(new)) if refname == self.origin && !is_zero(new) => {
                self.origin_refusal(refname, (!is_zero(old)).then_some(old), new)
            }
            _ => None,
        }
    }

    /// Whether the line creates its evidence ref (old all-zero, new non-zero) as the open intent lists it.
    fn evidence_creation(&self, line: &HookLine) -> bool {
        match (&line.old, &line.new, self.moves) {
            (HookValue::Oid(old), HookValue::Oid(new), Some(moves)) if is_zero(old) && !is_zero(new) => {
                intended(moves, line.refname, old.clone(), new.clone())
            }
            _ => false,
        }
    }

    /// No rule refuses whatever the hotfix rule is: a hotfix list only stands in for missing publish items. Items are
    /// judged by missing_items; the why names the missing ones by evidence_items_text.
    fn origin_refusal(&self, refname: &str, old: Option<&Oid>, new: &Oid) -> Option<String> {
        let Some(read) = self.evidence.iter().find(|e| e.old.as_ref() == old && e.new == *new) else {
            return Some(format!("the evidence for {refname} moving to {new} was not read, so it cannot move"));
        };
        if read.backward {
            return None;
        }
        let Some(rule) = self.rule else {
            return Some(format!("no evidence rule is set, so {refname} cannot move to {new}"));
        };
        let missing = missing_items(&rule.publish, &read.names);
        let hotfix_held = self.hotfix.is_some_and(|hotfix| missing_items(&hotfix.names, &read.names).is_empty());
        (!missing.is_empty() && !hotfix_held).then(|| {
            format!("{refname} cannot move to {new} without the publish evidence {}", evidence_items_text(&missing))
        })
    }
}
