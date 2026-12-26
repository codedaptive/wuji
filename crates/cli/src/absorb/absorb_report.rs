use wuji_types::{AbsorbAnswer, Fold, Left, Oid};

use verbs::report::{ExitCode, Holder, OutValue, Report};

/// What keeps a fix that absorb did not fold: a commit of its own.
pub(super) const SAVE_NEXT: &str = "ccwuji save \"<sentence>\"";

pub fn absorb_report(
    answer: &AbsorbAnswer,
    rule_left: &[Left],
    subject_of: &dyn Fn(&Oid) -> String,
    done_next: &str,
    holder: Holder,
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
            format!("folded {path}:{start},{count} into {} {}", fold.into.short_id(), subject_of(&fold.into))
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
            "commit {} of {} has more than one parent, so absorb rewrites nothing; nothing moved",
            commit.short_id(),
            holder.owner()
        )),
        AbsorbAnswer::Mismatch { paths } => {
            Some(format!("the rewritten commits do not match the fix at {}; nothing moved", paths.join(", ")))
        }
    };
    let (exit, outcome, owner, next) = match refused_line {
        None => (ExitCode::Done, "absorbed", None, if left.is_empty() { done_next } else { SAVE_NEXT }),
        Some(line) => {
            lines.push(line);
            (ExitCode::Refused, "refused", Some(holder.owner().to_string()), SAVE_NEXT)
        }
    };
    let (verb, outcome, next) = ("absorb".to_string(), outcome.to_string(), next.to_string());
    Report { verb, exit, outcome, lines, owner, next, fields }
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
