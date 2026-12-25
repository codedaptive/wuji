use crate::{Oid, RefMove};

use super::guard_owner::GUARD_OWNER;
use super::guarded_push::guarded_push;
use super::hook_value::HookValue;
use super::intended::intended;
use super::pack_line::pack_line;
use super::read_line::read_line;
use super::read_value::read_value;
use super::{GuardHook, GuardVerdict, RefFacts};
use crate::LandRefs;

const NEXT: &str = "bring your work in with `ccwuji join`, or ask for a landing";
const EVIDENCE: &str = "refs/wuji/evidence/";

pub fn guard_decide(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    protected: &[String],
    op_moves: Option<&[RefMove]>,
    packs: &[RefFacts],
) -> GuardVerdict {
    let moves = op_moves.unwrap_or_default();
    let mut lines = input.split('\n').filter(|line| !line.is_empty());
    match hook {
        GuardHook::ReferenceTransaction { state } if state == "prepared" => {
            lines.find_map(|line| transaction_refusal(line, refs, protected, moves, packs))
        }
        GuardHook::PrePush { remote, url, push_urls } => {
            match guarded_push(remote, url, push_urls.as_deref(), &refs.remote) {
                Some(true) => lines.find_map(|line| push_refusal(line, refs, protected, moves)),
                Some(false) => None,
                None => Some(refuse(format!(
                    "cannot read {0}'s push URLs, so the guard cannot tell whether the push to {url} is to {0}",
                    refs.remote
                ))),
            }
        }
        _ => None,
    }
    .unwrap_or(GuardVerdict::Allow)
}

fn transaction_refusal(
    line: &str,
    refs: &LandRefs,
    protected: &[String],
    moves: &[RefMove],
    packs: &[RefFacts],
) -> Option<GuardVerdict> {
    let Some([old, new, refname]) = read_line(line) else {
        return Some(unreadable("reference-transaction", line));
    };
    let (Some(old), Some(new)) = (read_value(old), read_value(new)) else {
        return Some(unreadable("reference-transaction", line));
    };
    if let (HookValue::Oid(old), HookValue::Oid(new)) = (old, new) {
        if pack_line(packs, refname, &old, &new) {
            return None;
        }
        if refname.starts_with(EVIDENCE) {
            return evidence_refusal(refname, moves, old, new);
        }
        if (old == new && !old.is_zero()) || intended(moves, refname, old, new) {
            return None;
        }
    } else if refname.starts_with(EVIDENCE) {
        return Some(refuse_record(refname));
    }
    branch_refusal(refname, refs, protected, || format!("only Wuji moves {refname}"))
}

fn push_refusal(line: &str, refs: &LandRefs, protected: &[String], moves: &[RefMove]) -> Option<GuardVerdict> {
    let Some([_, local_oid, remote_ref, remote_oid]) = read_line(line) else {
        return Some(unreadable("pre-push", line));
    };
    let (Ok(new), Ok(old)) = (Oid::parse(local_oid), Oid::parse(remote_oid)) else {
        return Some(unreadable("pre-push", line));
    };
    if remote_ref.starts_with(EVIDENCE) {
        return evidence_refusal(remote_ref, moves, old, new);
    }
    if intended(moves, remote_ref, old, new) {
        return None;
    }
    branch_refusal(remote_ref, refs, protected, || format!("only Wuji pushes {remote_ref} to {}", refs.remote))
}

fn evidence_refusal(refname: &str, moves: &[RefMove], old: Oid, new: Oid) -> Option<GuardVerdict> {
    let created = old.is_zero() && !new.is_zero() && intended(moves, refname, old, new);
    (!created).then(|| refuse_record(refname))
}

fn branch_refusal(
    refname: &str,
    refs: &LandRefs,
    protected: &[String],
    why: impl FnOnce() -> String,
) -> Option<GuardVerdict> {
    let branch = refname.strip_prefix("refs/heads/")?;
    if branch == refs.origin_branch || branch == refs.integration_branch {
        return Some(refuse(why()));
    }
    protected.iter().any(|b| b == branch).then(|| GuardVerdict::Refuse {
        why: why(),
        owner: "whoever publishes this repository".into(),
        next: format!("move it forward with `ccwuji promote {branch} <commit>`"),
    })
}

fn refuse_record(refname: &str) -> GuardVerdict {
    refuse(format!("only Wuji creates {refname}; an evidence record is never moved or deleted"))
}

fn refuse(why: String) -> GuardVerdict {
    GuardVerdict::Refuse { why, owner: GUARD_OWNER.into(), next: NEXT.into() }
}

fn unreadable(hook: &str, line: &str) -> GuardVerdict {
    refuse(format!("cannot read the {hook} hook's input line {line:?}"))
}
