use verbs::report::{ExitCode, OutValue};
use wuji_types::{BaseJoinAnswer, JoinAnswer};

use crate::join::{answer_part, AnswerPart};

const ON_PARENT: &str = "nothing to do: the checkout is on its parent";

pub(crate) fn checkout_answer_part(
    answer: &BaseJoinAnswer,
    branch: &str,
    parent: &str,
    moved: Option<&str>,
) -> Option<AnswerPart> {
    let done = |line: String, fields, outcome, next| AnswerPart {
        lines: vec![line],
        fields,
        exit: ExitCode::Done,
        outcome,
        next,
    };
    match answer {
        BaseJoinAnswer::Plain(JoinAnswer::Joined { request_tip, .. }) => {
            let rest =
                moved.map_or("nothing moved".to_string(), |moved| format!("{moved}; nothing else moved"));
            let line = format!("joined: {parent} already holds {branch} at {request_tip}; {rest}");
            Some(done(line, vec![text("tip", request_tip)], "joined", ON_PARENT))
        }
        BaseJoinAnswer::Plain(JoinAnswer::FastForwarded { from, to, .. }) => {
            let line = format!("joined: {parent} moved forward from {from} to {to}");
            Some(done(line, vec![text("from", from), text("to", to)], "joined", ON_PARENT))
        }
        BaseJoinAnswer::Rebased { from, to, base, .. } => {
            let onto = &base.base;
            let line = format!("rebased: {branch} moved from {from} to {to}, replayed onto {parent} at {onto}");
            let fields = vec![text("from", from), text("to", to), text("base", onto)];
            Some(done(line, fields, "rebased", "ccwuji join"))
        }
        BaseJoinAnswer::Plain(conflicted @ JoinAnswer::Conflicted { .. }) => {
            let mut part = answer_part(conflicted, branch, moved)?;
            if let Some(first) = part.lines.first_mut() {
                *first = first.replace("the request tip", "the checkout's tip");
            }
            Some(part)
        }
        BaseJoinAnswer::Plain(JoinAnswer::Rebased { .. } | JoinAnswer::FilesWritten { .. })
        | BaseJoinAnswer::ZoneJoined { .. }
        | BaseJoinAnswer::PartnersConflicted { .. }
        | BaseJoinAnswer::NothingToJoin { .. } => None,
    }
}

fn text(name: &str, value: impl ToString) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}
