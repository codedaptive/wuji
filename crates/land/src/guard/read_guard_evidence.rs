use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::{GitError, Oid};

use super::hook_lines::hook_lines;
use super::hook_value::HookValue;
use super::origin_evidence::OriginEvidence;
use super::GuardHook;
use crate::evidence::{evidence_for, EvidenceEntry};
use crate::LandRefs;

pub fn read_guard_evidence<G: ?Sized + GitHistory + GitObjects + GitRefs>(
    git: &G,
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
) -> Result<Vec<OriginEvidence>, GitError> {
    let origin = format!("refs/heads/{}", refs.origin_branch);
    hook_lines(hook, input, refs)
        .into_iter()
        .filter(|line| line.refname == origin)
        .filter_map(|line| match (line.old, line.new) {
            (HookValue::Oid(old), HookValue::Oid(new)) if !new.is_zero() => {
                Some(((!old.is_zero()).then_some(old), new))
            }
            _ => None,
        })
        .map(|(old, new)| read_one(git, old, new))
        .collect()
}

fn read_one<G: ?Sized + GitHistory + GitObjects + GitRefs>(
    git: &G,
    old: Option<Oid>,
    new: Oid,
) -> Result<OriginEvidence, GitError> {
    let backward = old.as_ref().is_some_and(|old| git.is_ancestor(&new, old).unwrap_or(false));
    let names = evidence_for(git, &new)?
        .into_iter()
        .filter_map(|entry| match entry {
            EvidenceEntry::Record(record) => Some(record.name),
            EvidenceEntry::Unreadable { .. } => None,
        })
        .collect();
    Ok(OriginEvidence { old, new, backward, names })
}
