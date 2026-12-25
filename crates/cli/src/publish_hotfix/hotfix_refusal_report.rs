//! hotfix_refusal_report: the report of a `ccwuji publish-hotfix` that land refused under the evidence rule and its
//! hotfix list (SPEC-land 10 and 11; SPEC-cli 06's publish-hotfix row).

use land::LandRefs;
use wuji_types::Oid;

use super::as_publish_hotfix;
use crate::landing::{evidence_refusal_report, EvidenceRefusal};
use crate::report::{ExitCode, OutValue, Report};

/// `push` is false under --no-push; `hotfix` the commit the verb was given. NoRule (no evidence rule, or one without
/// a hotfix list): exit 3 "no-evidence-rule", that no rule with a hotfix list is set and nothing was published, owned
/// by whoever sets up Wuji, next sets the list with init's --require-hotfix and --replace; field pushed (false).
/// EvidenceMissing and OriginUnevidenced: publish's evidence_refusal_report, told as publish-hotfix's
/// (as_publish_hotfix), so its next repeats publish-hotfix for `hotfix`.
pub(crate) fn hotfix_refusal_report(refusal: &EvidenceRefusal, push: bool, refs: &LandRefs, hotfix: &Oid) -> Report {
    match refusal {
        EvidenceRefusal::NoRule => Report {
            verb: "publish-hotfix".to_string(),
            exit: ExitCode::Refused,
            outcome: "no-evidence-rule".to_string(),
            lines: vec!["no evidence rule with a hotfix list is set".to_string(), "nothing was published".to_string()],
            owner: Some("whoever sets up Wuji in this repository".to_string()),
            next: "set one with ccwuji init ... --require-hotfix <name> --replace, keeping init's other flags as the \
                   config has them"
                .to_string(),
            fields: vec![("pushed".to_string(), OutValue::Bool(false))],
        },
        EvidenceRefusal::EvidenceMissing { .. } | EvidenceRefusal::OriginUnevidenced { .. } => {
            as_publish_hotfix(evidence_refusal_report(refusal, Some(push), refs), hotfix)
        }
    }
}
