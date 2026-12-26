use super::{MoveCause, PendingMove};
use verbs::report::OutValue;

pub fn finished_move_part(finished: Option<&PendingMove>) -> (Vec<String>, Vec<(String, OutValue)>) {
    let lines = finished
        .map(|moved| {
            let stands = match moved.cause {
                MoveCause::Rebase => "the folder stands at the last rebase's tip".to_string(),
                MoveCause::FastForward => "the folder stands where a join fast-forwarded the branch".to_string(),
                MoveCause::Undo => "the folder stands where the undo put the branch back".to_string(),
                MoveCause::Absorb => "the folder's index stands at the absorb's tip".to_string(),
                MoveCause::UndoAbsorb => "the folder's index stands where the undo put the branch back".to_string(),
                MoveCause::Keep { attempt } => format!("the folder stands at folder keep {attempt}'s tip"),
            };
            format!("{stands}: {} -> {}", moved.old, moved.new)
        })
        .into_iter()
        .collect();
    let tip = |pick: fn(&PendingMove) -> String| finished.map_or(OutValue::Null, |moved| OutValue::Text(pick(moved)));
    let fields = vec![
        ("finished_move_from".to_string(), tip(|moved| moved.old.to_string())),
        ("finished_move_to".to_string(), tip(|moved| moved.new.to_string())),
    ];
    (lines, fields)
}
