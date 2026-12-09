//! HotfixRule: the evidence rule's optional `hotfix` list (SPEC-land 11, "The rule's hotfix names"). A bare type; tests/hotfix_zit
//! exercises it through publish_hotfix_recorded, and guard_decide_with_hotfix_tests through the guard.

/// The items (a name, or names joined by `|`) each hotfix commit must hold before publish_hotfix_recorded moves origin
/// to it. An empty list is the
/// operator's choice to require nothing; no `hotfix` key at all is no HotfixRule, and a hotfix is then refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HotfixRule {
    pub names: Vec<String>,
}
