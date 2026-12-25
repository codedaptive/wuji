use crate::evidence::missing_names;
use wuji_types::{evidence_items_text, EvidenceEntry, EvidenceRule, HotfixRule};

pub(crate) fn origin_rule_gap(
    rule: Option<&EvidenceRule>,
    hotfix_rule: Option<&HotfixRule>,
    entries: &[EvidenceEntry],
) -> Option<String> {
    let Some(rule) = rule else {
        return Some("the origin has no evidence rule".into());
    };
    let lacked = missing_names(&rule.publish, entries);
    if lacked.is_empty() || hotfix_rule.is_some_and(|hotfix| missing_names(&hotfix.names, entries).is_empty()) {
        return None;
    }
    Some(format!("the origin's rule lacks {}", evidence_items_text(&lacked)))
}
