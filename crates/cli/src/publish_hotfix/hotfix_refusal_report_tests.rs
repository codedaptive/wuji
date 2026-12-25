// codechi:test rit
//! hotfix_refusal_report: NoRule in publish-hotfix's own words (SPEC-cli 06: next `ccwuji init ... --require-hotfix
//! <name> --replace`), EvidenceMissing (plain names, and an item with alternatives named in next) and
//! OriginUnevidenced as publish's (SPEC-land 10), repeating publish-hotfix.

use land::LandRefs;
use wuji_types::Oid;

use super::hotfix_refusal_report;
use crate::landing::EvidenceRefusal;
use crate::report::{ExitCode, OutValue, Report};

const HOTFIX: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const FOUND: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn refused(outcome: &str, lines: &[&str], owner: &str, next: &str, mut fields: Vec<(String, OutValue)>) -> Report {
    fields.push(("pushed".to_string(), OutValue::Bool(false)));
    Report {
        verb: "publish-hotfix".to_string(),
        exit: ExitCode::Refused,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields,
    }
}

#[test]
fn hotfix_refusal_report_cases() {
    let names = vec!["security".to_string(), "tests".to_string()];
    let missing = |names: &[&str]| ("missing".to_string(), OutValue::Texts(names.iter().map(ToString::to_string).collect()));
    let text = |name: &str, value: &str| (name.to_string(), OutValue::Text(value.to_string()));
    let rows: Vec<(&str, EvidenceRefusal, bool, Report)> = vec![
        (
            "no rule with a hotfix list",
            EvidenceRefusal::NoRule,
            true,
            refused(
                "no-evidence-rule",
                &["no evidence rule with a hotfix list is set", "nothing was published"],
                "whoever sets up Wuji in this repository",
                "set one with ccwuji init ... --require-hotfix <name> --replace, keeping init's other flags as the \
                 config has them",
                Vec::new(),
            ),
        ),
        (
            "hotfix names missing, push off",
            EvidenceRefusal::EvidenceMissing { commit: oid(HOTFIX), names: names.clone() },
            false,
            refused(
                "evidence-missing",
                &[&format!("{HOTFIX} lacks the evidence security, tests, so nothing was pushed or moved")],
                &format!("whoever proves and reviews {HOTFIX}"),
                &format!(
                    "record each with ccwuji evidence add <name> {HOTFIX} --actor <name> once it is proven, then \
                     ccwuji publish-hotfix {HOTFIX} --no-push --actor <name>"
                ),
                vec![text("commit", HOTFIX), missing(&["security", "tests"])],
            ),
        ),
        (
            "hotfix item with alternatives missing, push on",
            EvidenceRefusal::EvidenceMissing { commit: oid(HOTFIX), names: vec!["ccjin-proven|g7-passed".to_string()] },
            true,
            refused(
                "evidence-missing",
                &[&format!("{HOTFIX} lacks the evidence one of ccjin-proven, g7-passed, so nothing was pushed or moved")],
                &format!("whoever proves and reviews {HOTFIX}"),
                &format!(
                    "record one of ccjin-proven, g7-passed with ccwuji evidence add <name> {HOTFIX} --actor <name> once \
                     it is proven, then ccwuji publish-hotfix {HOTFIX} --actor <name>"
                ),
                vec![text("commit", HOTFIX), missing(&["ccjin-proven|g7-passed"])],
            ),
        ),
        (
            "the remote moved to a commit without the names",
            EvidenceRefusal::OriginUnevidenced { found: oid(FOUND), names: vec!["proof".to_string()] },
            true,
            refused(
                "origin-unevidenced",
                &[
                    &format!("origin's main was moved to {FOUND}, published without the evidence proof"),
                    "the local main stays where it was and nothing was backed out, so the landing is still in flight",
                ],
                &format!("whoever pushed {FOUND} to origin"),
                &format!(
                    "record them with ccwuji evidence add <name> {FOUND} --actor <name> once it is proven, or ask \
                     whoever pushed it, then ccwuji publish-hotfix {HOTFIX} --actor <name> again"
                ),
                vec![text("found", FOUND), missing(&["proof"])],
            ),
        ),
    ];
    for (name, refusal, push, expected) in rows {
        assert_eq!(hotfix_refusal_report(&refusal, push, &refs(), &oid(HOTFIX)), expected, "{name}");
    }
}
