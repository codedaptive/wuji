use verbs::context::FolderContext;
use verbs::lock::locked_two_act_waiting;
use verbs::report::{ExitCode, Holder, Report};
use wuji_types::{ListedRecord, SnapshotTarget};

use super::{
    local_push_run, no_remote_report, save_push_args, save_push_attempt_refusal, save_push_plan, save_push_report,
    stopped_report, PushFacts,
};
use crate::join::RequestRun;
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::push_answer::{push_answer_for, PushVerb};
use crate::save::{checkout_run_for, save_run_for};
use crate::shell::ShellContext;
use crate::status::next_as_status;
use crate::with_op_log;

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
    let run = match save_push_run(context) {
        Ok(run) => run,
        Err(report) => return stopped_report(report, &facts(None)),
    };
    if matches!(run.target, SnapshotTarget::Request { attempt: Some(_), .. }) {
        return save_push_attempt_refusal(&facts(Some(run.request_ref.as_str())));
    }
    let Some(remote) = checkpoint else {
        return no_remote_report(&facts(Some(run.request_ref.as_str())));
    };
    with_op_log(&run.git, &run.folder.common, |log| {
        let push_run = match note_recovered(locked_two_act_waiting(
            log,
            (&run.lock, run.own_lock.as_ref()),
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
        let answer = match save_push_plan(&run.target, &run.request_ref, &push_run.tip) {
            Ok(plan) => land::push_branch(&run.git, log, remote, plan, actor),
            Err(refused) => refused,
        };
        let verb = PushVerb::SavePush { holder: Holder::of(&run.target) };
        let pushed = push_answer_for(&answer, remote, &run.request_ref, &push_run.tip, verb);
        let done_next = match (pushed.exit, &run.target) {
            (ExitCode::Done, SnapshotTarget::Checkout { .. }) => "nothing to do".to_string(),
            (ExitCode::Done, SnapshotTarget::Request { .. }) => next_as_status(context, &run, VERB),
            _ => String::new(),
        };
        save_push_report(&pushed, &push_run, &done_next)
    })
}

fn save_push_run(context: &ShellContext) -> Result<RequestRun<'_>, Report> {
    match &context.folder {
        Some(folder @ FolderContext { record: ListedRecord::Checkout(record), .. }) => {
            checkout_run_for(context, folder, record, VERB)
        }
        _ => save_run_for(context, VERB),
    }
}
