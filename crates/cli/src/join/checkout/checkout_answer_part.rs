use verbs::report::{ExitCode, Holder};
use wuji_types::{BaseJoinAnswer, JoinAnswer};

use crate::join::{answer_part, text_field, AnswerPart};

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
            Some(done(line, vec![text_field("tip", request_tip)], "joined", Holder::Checkout.joined_next()))
        }
        BaseJoinAnswer::Plain(JoinAnswer::FastForwarded { from, to, .. }) => {
            let line = format!("joined: {parent} moved forward from {from} to {to}");
            let fields = vec![text_field("from", from), text_field("to", to)];
            Some(done(line, fields, "joined", Holder::Checkout.joined_next()))
        }
        BaseJoinAnswer::Rebased { from, to, base, .. } => {
            let onto = &base.base;
            let line = format!("rebased: {branch} moved from {from} to {to}, replayed onto {parent} at {onto}");
            let fields = vec![text_field("from", from), text_field("to", to), text_field("base", onto)];
            Some(done(line, fields, "rebased", "ccwuji join"))
        }
        BaseJoinAnswer::Plain(conflicted @ JoinAnswer::Conflicted { .. }) => {
            answer_part(conflicted, branch, moved, Holder::Checkout)
        }
        BaseJoinAnswer::Plain(JoinAnswer::Rebased { .. } | JoinAnswer::FilesWritten { .. })
        | BaseJoinAnswer::ZoneJoined { .. }
        | BaseJoinAnswer::PartnersConflicted { .. }
        | BaseJoinAnswer::NothingToJoin { .. } => None,
    }
}
