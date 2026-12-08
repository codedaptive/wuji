//! absorb_report: the report of join's answer to an absorb (SPEC-cli 02, "ccwuji absorb"). absorb_report_tests
//! covers each answer.

use ::join::{AbsorbAnswer, Fold, Left};
use gitio::Oid;

use crate::report::{ExitCode, OutValue, Report};

/// What keeps a fix that absorb did not fold: a commit of its own.
const SAVE_NEXT: &str = "ccwuji save \"<sentence>\"";

/// Absorbed: exit 0, outcome "absorbed"; one line per fold, `folded <path>:<start>,<count> into <short id> <subject>`
/// (`subject_of` the rewritten commit's subject), then one per left hunk or path, `rule_left` first, then the
/// answer's: `left <path>:<start>,<count>: <why>`, or `left <path>: <why>` for a whole path. next: SAVE_NEXT when any
/// is left, else `done_next`. NothingToFold: exit 3, the left lines, then `nothing was folded`. OwnMerge and Mismatch:
/// exit 3, join's reason with `nothing moved`. Every exit 3 is outcome "refused", owner this request, next SAVE_NEXT.
/// Fields, on every answer: from and to (Null but for Absorbed), folded [{path, start, count, commit, into}] and left
/// [{path, start, count, why}], start and count Null for a path left whole.
pub fn absorb_report(
    answer: &AbsorbAnswer,
    rule_left: &[Left],
    subject_of: &dyn Fn(&Oid) -> String,
    done_next: &str,
) -> Report {
    let (from, to, folded, answer_left): (Option<&Oid>, Option<&Oid>, &[Fold], &[Left]) = match answer {
        AbsorbAnswer::Absorbed { from, to, folded, left } => (Some(from), Some(to), folded, left),
        AbsorbAnswer::NothingToFold { left } => (None, None, &[], left),
        AbsorbAnswer::OwnMerge { .. } | AbsorbAnswer::Mismatch { .. } => (None, None, &[], &[]),
    };
    let left: Vec<&Left> = rule_left.iter().chain(answer_left).collect();
    let mut lines: Vec<String> = folded
        .iter()
        .map(|fold| {
            let (path, start, count) = (&fold.path, fold.start, fold.count);
            format!("folded {path}:{start},{count} into {} {}", short_id(&fold.into), subject_of(&fold.into))
        })
        .collect();
    lines.extend(left.iter().map(|one| match (one.start, one.count) {
        (Some(start), Some(count)) => format!("left {}:{start},{count}: {}", one.path, one.why),
        _ => format!("left {}: {}", one.path, one.why),
    }));
    let fields = vec![
        ("from".to_string(), from.map_or(OutValue::Null, |id| OutValue::Text(id.as_str().to_string()))),
        ("to".to_string(), to.map_or(OutValue::Null, |id| OutValue::Text(id.as_str().to_string()))),
        ("folded".to_string(), OutValue::List(folded.iter().map(fold_value).collect())),
        ("left".to_string(), OutValue::List(left.iter().map(|one| left_value(one)).collect())),
    ];
    let refused_line = match answer {
        AbsorbAnswer::Absorbed { .. } => None,
        AbsorbAnswer::NothingToFold { .. } => Some("nothing was folded".to_string()),
        AbsorbAnswer::OwnMerge { commit } => Some(format!(
            "commit {} of this request has more than one parent, so absorb rewrites nothing; nothing moved",
            commit.as_str()
        )),
        AbsorbAnswer::Mismatch { paths } => {
            Some(format!("the rewritten commits do not match the fix at {}; nothing moved", paths.join(", ")))
        }
    };
    let (exit, outcome, owner, next) = match refused_line {
        None => (ExitCode::Done, "absorbed", None, if left.is_empty() { done_next } else { SAVE_NEXT }),
        Some(line) => {
            lines.push(line);
            (ExitCode::Refused, "refused", Some("this request".to_string()), SAVE_NEXT)
        }
    };
    let (verb, outcome, next) = ("absorb".to_string(), outcome.to_string(), next.to_string());
    Report { verb, exit, outcome, lines, owner, next, fields }
}

/// The first 12 hex digits of `id`: gitio's Oid has no short form of its own.
fn short_id(id: &Oid) -> &str {
    let full = id.as_str();
    &full[..full.len().min(12)]
}

fn fold_value(fold: &Fold) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(fold.path.clone())),
        ("start".to_string(), number(Some(fold.start))),
        ("count".to_string(), number(Some(fold.count))),
        ("commit".to_string(), OutValue::Text(fold.commit.as_str().to_string())),
        ("into".to_string(), OutValue::Text(fold.into.as_str().to_string())),
    ])
}

fn left_value(left: &Left) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(left.path.clone())),
        ("start".to_string(), number(left.start)),
        ("count".to_string(), number(left.count)),
        ("why".to_string(), OutValue::Text(left.why.clone())),
    ])
}

/// A line number or count as a JSON number; Null for None, and for a count past u64, which no file reaches.
fn number(n: Option<usize>) -> OutValue {
    n.and_then(|n| u64::try_from(n).ok()).map_or(OutValue::Null, OutValue::Number)
}
