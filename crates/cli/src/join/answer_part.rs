use wuji_types::JoinAnswer;

use super::then_moved::then_moved;
use super::{text_field, AnswerPart};
use verbs::report::{ExitCode, Holder, OutValue};

pub fn answer_part(
    answer: &JoinAnswer,
    request_ref: &str,
    moved: Option<&str>,
    holder: Holder,
) -> Option<AnswerPart> {
    let tip = holder.tip();
    Some(match answer {
        JoinAnswer::Joined { zone_ref, request_tip } => AnswerPart {
            lines: vec![match moved {
                None => format!("joined: {tip} {request_tip} is already in {zone_ref}; nothing moved"),
                Some(moved) => format!(
                    "joined: {tip} {request_tip} is already in {zone_ref}; {moved}; nothing else moved"
                ),
            }],
            fields: vec![text_field("zone_ref", zone_ref), text_field("request_tip", request_tip)],
            exit: ExitCode::Done,
            outcome: "joined",
            next: holder.joined_next(),
        },
        JoinAnswer::FastForwarded { zone_ref, from, to } => AnswerPart {
            lines: vec![format!("joined: {zone_ref} moved forward from {from} to {to}{}", then_moved(moved))],
            fields: vec![text_field("zone_ref", zone_ref), text_field("from", from), text_field("to", to)],
            exit: ExitCode::Done,
            outcome: "joined",
            next: holder.joined_next(),
        },
        JoinAnswer::Rebased { from, to, .. } => AnswerPart {
            lines: vec![format!(
                "rebased: {request_ref} moved from {from} to {to}, replayed onto the zone; the folder moved with it{}",
                then_moved(moved)
            )],
            fields: vec![text_field("from", from), text_field("to", to)],
            exit: ExitCode::Done,
            outcome: "rebased",
            next: "ccwuji join",
        },
        JoinAnswer::Conflicted { commit, files, state, .. } => {
            let paths: Vec<String> = files.iter().map(|file| file.display().to_string()).collect();
            let refs = moved.map_or("no ref moved".to_string(), |moved| format!("{moved}; no other ref moved"));
            let mut lines = vec![format!(
                "conflicted: commit {commit} did not apply; {refs} and the folder stays at {tip}"
            )];
            lines.extend(paths.iter().map(|path| format!("  {path}")));
            lines.push(
                "ccwuji resolve writes both sides into these files with markers; fix them, then run ccwuji resolve again"
                    .to_string(),
            );
            AnswerPart {
                lines,
                fields: vec![
                    text_field("commit", commit),
                    ("files".to_string(), OutValue::Texts(paths)),
                    text_field("state", state.display()),
                ],
                exit: ExitCode::Conflict,
                outcome: "conflicted",
                next: "ccwuji resolve",
            }
        }
        JoinAnswer::FilesWritten { .. } => return None,
    })
}
