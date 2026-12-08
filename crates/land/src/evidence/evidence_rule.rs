//! EvidenceRule: the repository's evidence rule, the config's `evidence` key. A bare type; tests/evidence_zit
//! (recording.rs) exercises it through missing_evidence.

/// The items each squash commit must hold before it lands (`land`), and the items the integration commit publish
/// would push must hold (`publish`). An item is one name, or names joined by `|` of which any one suffices. Both empty is the operator's choice to require nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRule {
    pub land: Vec<String>,
    pub publish: Vec<String>,
}
