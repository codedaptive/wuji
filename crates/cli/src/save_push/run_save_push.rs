use verbs::lock::locked_act_waiting;
use verbs::report::{ExitCode, Report};
use wuji_types::{FolderKind, SnapshotTarget};

use super::{
    local_push_run, no_remote_report, push_answer_for, save_push_args, save_push_attempt_refusal, save_push_report,
    stopped_report, PushFacts,
};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::save::save_run_for;
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "save-push";

pub fn run_save_push(context: &ShellContext) -> Report {
    let checkpoint = context.config.as_ref().and_then(|config| config.checkpoint_remote.as_deref());
    let facts = |refname: Option<&str>| PushFacts {
        remote: checkpoint.map(str::to_string),
        refname: refname.map(str::to_string),
        ..PushFacts::default()
    };
    let args = match save_push_args(&context.args.rest, context.args.json) {
        Ok(args) => args,
        Err(report) if report.exit == ExitCode::Usage => return report,
        Err(report) => return stopped_report(report, &facts(None)),
    };
    let read = save_run_for(context, VERB).and_then(|run| Ok((record_for_verb(VERB, run.folder)?.kind, run)));
    let (kind, run) = match read {
        Ok(read) => read,
        Err(report) => return stopped_report(report, &facts(None)),
    };
    if matches!(kind, FolderKind::Attempt(_)) {
        return save_push_attempt_refusal(&facts(Some(run.request_ref.as_str())));
    }
    let Some(remote) = checkpoint else {
        return no_remote_report(&facts(Some(run.request_ref.as_str())));
    };
    with_op_log(&run.git, &run.folder.common, |log| {
        let push_run = match note_recovered(locked_act_waiting(
            log,
            &run.lock,
            &run.key,
            context.join_wait(),
            &wait_notice,
            VERB,
            None,
            || local_push_run(&run, log, args, remote),
        )) {
            Ok(Ok(push_run)) => push_run,
            Ok(Err(report)) => return report,
            Err(report) => return stopped_report(report, &facts(Some(run.request_ref.as_str()))),
        };
        let (SnapshotTarget::Request { actor, .. } | SnapshotTarget::Checkout { actor, .. }) = &run.target;
        let answer = land::push_checkpoint(&run.git, log, remote, &run.request_ref, &push_run.tip, actor);
        let pushed = push_answer_for(&answer, remote, &run.request_ref);
        let done_next =
            if pushed.exit == ExitCode::Done { next_as_status(context, &run, VERB) } else { String::new() };
        save_push_report(&pushed, &push_run, &done_next)
    })
}
