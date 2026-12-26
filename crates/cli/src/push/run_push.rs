use std::path::Path;

use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{failure_report, ExitCode, Report};
use wuji_api::{GitRefs, GitRepo};

use super::{parse_push_args, push_lock, push_report};
use crate::lock::wait_notice;
use crate::moot::note_recovered;
use crate::push_answer::{push_answer_for, PushVerb};
use crate::shell::ShellContext;
use crate::with_op_log;

const VERB: &str = "push";

pub fn run_push(context: &ShellContext, cwd: &Path) -> Report {
    let args = &context.args;
    let (branch, remote) = match parse_push_args(&args.rest) {
        Ok(parsed) => parsed,
        Err(reason) => return usage_report(&UsageError { verb: Some(VERB.into()), reason, json: args.json }),
    };
    let configured = context.config.as_ref().and_then(|config| config.remote.as_deref());
    let Some(remote) = remote.as_deref().or(configured) else {
        return Report {
            verb: VERB.into(),
            exit: ExitCode::Usage,
            outcome: "bad-config".into(),
            lines: vec!["no remote is named, so push has nowhere to push; nothing ran".into()],
            owner: None,
            next: "ccwuji push <branch> --remote <name>, or ccwuji init --remote <name> --replace".into(),
            fields: Vec::new(),
        };
    };
    let refname = format!("refs/heads/{branch}");
    let lock = match push_lock(&branch) {
        Ok(lock) => lock,
        Err(report) => return report,
    };
    let git = Git::new(cwd);
    let common = match git.common_dir() {
        Ok(common) => common,
        Err(_) => return failure_report(VERB, "git could not name the repository's common dir"),
    };
    let key = op_key(args.key.as_deref(), VERB, &common, &[]);
    with_op_log(&git, &common, |log| {
        let tip = note_recovered(locked_act_waiting(
            log,
            &lock,
            &key,
            context.join_wait(),
            &wait_notice,
            VERB,
            None,
            || match git.read_ref(&refname) {
                Ok(Some(tip)) => Ok(tip),
                Ok(None) => Err(Report {
                    verb: VERB.into(),
                    exit: ExitCode::Refused,
                    outcome: "refused".into(),
                    lines: vec![format!("{branch} does not exist")],
                    owner: None,
                    next: "name a local branch: ccwuji push <branch>".into(),
                    fields: Vec::new(),
                }),
                Err(_) => Err(failure_report(VERB, &format!("git could not read {refname}"))),
            },
        ))?;
        let answer = land::push_branch(
            &git,
            log,
            remote,
            wuji_types::PushPlan { kind: VERB.into(), refname: refname.clone(), tip: tip.clone(), kept: None },
            &context.actor,
        );
        let pushed = push_answer_for(&answer, remote, &refname, &tip, PushVerb::Push { branch: &branch });
        Ok(push_report(&pushed, &branch, &tip, remote, &refname))
    })
    .unwrap_or_else(|report| report)
}
