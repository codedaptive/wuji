//! needs_rule: whether the guard's verdict on the origin lines needs the config's evidence rule, so whether
//! run_guard_hook reads config.json. Pure; needs_rule_tests covers it.

use wuji_types::{OriginEvidence, RefFacts};

/// True when some entry of `evidence` is not a pack's create. `origin` is the origin branch's refname
/// (`refs/heads/<origin_branch>`). A pack's create is a line `0… X` (`old` None) where the first entry of `packs`
/// for `origin` resolves to X: git pack-refs copying origin into packed-refs, which SPEC-land 06 decides without
/// the publish evidence. It is the rule land's pack_line applies to a create. A delete has no evidence entry
/// (land::read_guard_evidence reads only lines creating or moving origin to a commit), so it never needs the rule.
pub(crate) fn needs_rule(evidence: &[OriginEvidence], packs: &[RefFacts], origin: &str) -> bool {
    let resolved = packs.iter().find(|facts| facts.refname == origin).and_then(|facts| facts.resolved.as_ref());
    evidence.iter().any(|entry| entry.old.is_some() || resolved != Some(&entry.new))
}
