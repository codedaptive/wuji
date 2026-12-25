use verbs::report::{failure_report, Report};
use verbs::request_base::recorded_base_of;
use wuji_api::LogOps;
use wuji_types::{BaseJoinAnswer, JoinAnswer};

use super::{
    checkout_answer_part, checkout_move_refusal_report, checkout_nothing_to_join_report, follow_parent, ParentFollower,
};
use crate::folder::move_folder_with_config;
use crate::join::{rewrite_record_to, AnswerPart, RequestRun};

const VERB: &str = "join";

pub(crate) fn follow_checkout_answer<L: LogOps>(
    run: &RequestRun,
    log: &L,
    (branch, parent): (&str, &str),
    followers: &[ParentFollower],
    answer: &BaseJoinAnswer,
    moved: Option<&str>,
) -> Result<(AnswerPart, Vec<String>), Report> {
    if let BaseJoinAnswer::NothingToJoin { base } = answer {
        return Err(checkout_nothing_to_join_report(branch, parent, &base.base, moved));
    }
    let Some(part) = checkout_answer_part(answer, branch, parent, moved) else {
        return Err(failure_report(VERB, "join gave an answer that no checkout's join has"));
    };
    let not_followed = match answer {
        BaseJoinAnswer::Plain(JoinAnswer::FastForwarded { from, to, .. }) => {
            follow_parent(run, parent, followers, from, to)
        }
        BaseJoinAnswer::Rebased { from, to, base, .. } => {
            let done = part.lines.concat();
            rewrite_record_to(run, VERB, Ok(Some(recorded_base_of(base))), Some(&done), moved)?;
            let folder = &run.folder.toplevel;
            move_folder_with_config(&run.git, log, run.config, folder, from, to, None, branch, run.folders_wait)
                .map_err(|error| checkout_move_refusal_report(VERB, &error, vec![done], moved))?;
            Vec::new()
        }
        _ => Vec::new(),
    };
    Ok((part, not_followed))
}
