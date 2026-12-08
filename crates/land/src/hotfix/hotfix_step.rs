//! HotfixStep: what publish_hotfix_checked's read decides, as decide_hotfix answers it. A bare type;
//! decide_hotfix_tests takes each variant.

/// Repeat: the local origin already stands at the hotfix (a run whose step 2 ran). NotOnOrigin: the hotfix's parents
/// are not exactly the local origin. NoRule: no hotfix rule. EvidenceMissing: the hotfix does not hold the rule's items `names`,
/// as written, in rule order. Publish: the hotfix may be published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HotfixStep {
    Repeat,
    NotOnOrigin,
    NoRule,
    EvidenceMissing { names: Vec<String> },
    Publish,
}
