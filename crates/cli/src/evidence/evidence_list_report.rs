//! evidence_list_report: the answer of `ccwuji evidence list`: a commit's evidence, then what the config's rule still
//! needs for it (SPEC-cli 06; SPEC-land 10 "The rule").

use land::{evidence_items_text, EvidenceEntry, EvidenceGap, EvidenceRule};
use wuji_types::Oid;

use super::record_value;
use crate::landing::{evidence_names_text, NO_EVIDENCE_REQUIRED, NO_RULE_NEXT, NO_RULE_SET};
use crate::report::{ExitCode, OutValue, Report};

/// Exit 0, outcome "listed". Lines: "evidence for <commit>"; one per readable record (name, actor, time, and the
/// detail when it has one), one per unreadable entry (name and why; it counts as missing), or a line saying there is
/// none; then:
/// - no rule: NO_RULE_SET, next NO_RULE_NEXT, field `missing` null;
/// - both lists empty: NO_EVIDENCE_REQUIRED, `missing` [];
/// - else the name of each `land` gap (missing_evidence's answer at EvidenceStage::Land for this commit), then of each
///   `publish` gap whose name the land gaps do not already hold, so a name in both lists shows once, under land; each
///   line names its stage and reads the item through land::evidence_items_text, and next says how to record one, or
///   names the missing items that way when any has '|'. No gap: a line saying nothing is missing.
///
/// Field `records`: a list of each readable record's object (record_value), in `entries`' order; `missing`: a list of
/// `{name, stage}` objects, stage "land" or "publish". Next is "nothing to do" when nothing is missing.
pub fn evidence_list_report(
    commit: &Oid,
    entries: &[EvidenceEntry],
    rule: Option<&EvidenceRule>,
    land: &[EvidenceGap],
    publish: &[EvidenceGap],
) -> Report {
    let mut lines = vec![format!("evidence for {commit}")];
    lines.extend(entries.iter().map(entry_line));
    if entries.is_empty() {
        lines.push("no evidence is recorded for this commit".to_string());
    }
    let records = entries
        .iter()
        .filter_map(|entry| if let EvidenceEntry::Record(record) = entry { Some(record_value(record)) } else { None });
    let mut fields = vec![("records".to_string(), OutValue::List(records.collect()))];
    let mut next = "nothing to do".to_string();
    match rule {
        None => {
            lines.push(NO_RULE_SET.to_string());
            next = NO_RULE_NEXT.to_string();
            fields.push(("missing".to_string(), OutValue::Null));
        }
        Some(rule) if rule.land.is_empty() && rule.publish.is_empty() => {
            lines.push(NO_EVIDENCE_REQUIRED.to_string());
            fields.push(("missing".to_string(), OutValue::List(Vec::new())));
        }
        Some(_) => {
            let missing = gap_names(land, publish);
            if missing.is_empty() {
                lines.push("nothing missing: every name the rule asks for is recorded".to_string());
            } else {
                next = missing_next(&missing, commit);
            }
            lines.extend(
                missing.iter().map(|(name, stage)| {
                    format!("missing {}, which {stage} checks", evidence_items_text(&[name.to_string()]))
                }),
            );
            fields.push(("missing".to_string(), OutValue::List(missing.iter().map(missing_value).collect())));
        }
    }
    Report {
        verb: "evidence".to_string(),
        exit: ExitCode::Done,
        outcome: "listed".to_string(),
        lines,
        owner: None,
        next,
        fields,
    }
}

fn entry_line(entry: &EvidenceEntry) -> String {
    match entry {
        EvidenceEntry::Record(record) if record.detail.is_empty() => {
            format!("{}: recorded by {} at {}", record.name, record.actor, record.time)
        }
        EvidenceEntry::Record(record) => {
            format!("{}: recorded by {} at {}; {}", record.name, record.actor, record.time, record.detail)
        }
        EvidenceEntry::Unreadable { name, why, .. } => format!("{name}: unreadable, so counted as missing: {why}"),
    }
}

/// How next records the missing items: each named through land::evidence_items_text when any has '|'
/// (evidence_names_text).
fn missing_next(missing: &[(&str, &'static str)], commit: &Oid) -> String {
    let names: Vec<String> = missing.iter().map(|(name, _)| name.to_string()).collect();
    match evidence_names_text(&names) {
        None => format!("record each missing name once it holds: ccwuji evidence add <name> {commit} --actor <name>"),
        Some(text) => format!("record {text} with ccwuji evidence add <name> {commit} --actor <name>"),
    }
}

/// Each land gap's name, then each publish gap's name that no land gap holds, with its stage.
fn gap_names<'a>(land: &'a [EvidenceGap], publish: &'a [EvidenceGap]) -> Vec<(&'a str, &'static str)> {
    let publish_only = publish.iter().filter(|gap| !land.iter().any(|held| held.name == gap.name));
    land.iter()
        .map(|gap| (gap.name.as_str(), "land"))
        .chain(publish_only.map(|gap| (gap.name.as_str(), "publish")))
        .collect()
}

fn missing_value((name, stage): &(&str, &'static str)) -> OutValue {
    OutValue::Object(vec![
        ("name".to_string(), OutValue::Text(name.to_string())),
        ("stage".to_string(), OutValue::Text(stage.to_string())),
    ])
}
