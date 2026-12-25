use wuji_types::Oid;
use land::Checkpoint;

use super::PushAnswer;
use verbs::report::ExitCode;

const SAVED: &str = "the commit is saved here";
const AGAIN: &str = "ccwuji save-push";

pub fn push_answer_for(answer: &Checkpoint, remote: &str, refname: &str) -> PushAnswer {
    let again = || Some(AGAIN.to_string());
    match answer {
        Checkpoint::Pushed { id, kept } => {
            let kept_line = kept.iter().map(|kept| format!("kept {remote}'s earlier {refname} at {kept}"));
            let lines = kept_line.chain([format!("pushed {refname} to {remote}; {remote} holds {id}")]).collect();
            PushAnswer {
                remote_commit: Some(id.clone()),
                kept: kept.clone(),
                ..plain(ExitCode::Done, "pushed", lines, None, None)
            }
        }
        Checkpoint::AlreadyThere { id } => {
            let line = format!("{refname} on {remote} is already at {id}");
            PushAnswer { remote_commit: Some(id.clone()), ..plain(ExitCode::Done, "already-pushed", vec![line], None, None) }
        }
        Checkpoint::NotVerified { remote_id } => {
            let holds = remote_id.as_ref().map_or("nothing".to_string(), ToString::to_string);
            let line = format!("pushed {refname} to {remote}, but {remote} holds {holds}; {SAVED}");
            PushAnswer {
                remote_commit: remote_id.clone(),
                ..plain(ExitCode::Failure, "check-mismatch", vec![line], None, again())
            }
        }
        Checkpoint::Diverged { remote_id, missing_here } => diverged(remote_id.as_ref(), *missing_here, remote, refname),
        Checkpoint::RemoteRefused { why } => PushAnswer {
            reason: Some(why.clone()),
            ..plain(
                ExitCode::Refused,
                "push-refused",
                vec![format!("{SAVED}; {remote} refused {refname}: {why}")],
                Some(format!("whoever runs {remote}")),
                Some(format!("fix what {remote} refused, then {AGAIN}")),
            )
        },
        Checkpoint::Unreachable { reason } => {
            let first = reason.lines().next().unwrap_or_default();
            let line = format!("{SAVED}; {remote} could not be reached: {first}");
            let whole = reason.strip_suffix('\n').map_or(reason.as_str(), |rest| rest.trim_end_matches('\r'));
            PushAnswer {
                reason: Some(whole.to_string()),
                ..plain(ExitCode::Failure, "remote-unreachable", vec![line], None, again())
            }
        }
        Checkpoint::LocalHookRefused { output } => {
            let first = format!("{SAVED}; this repository's pre-push hook refused the push to {remote}; nothing was pushed");
            let lines = [first].into_iter().chain(output.iter().map(|line| format!("output: {line}"))).collect();
            PushAnswer {
                reason: Some(output.join("\n")),
                ..plain(
                    ExitCode::Refused,
                    "push-refused",
                    lines,
                    Some("whoever maintains the pre-push hook".to_string()),
                    Some(format!("fix what it reports, then {AGAIN}")),
                )
            }
        }
        Checkpoint::Failed { reason } => {
            let line = format!("{SAVED}; pushing {refname} to {remote} failed: {reason}");
            PushAnswer {
                reason: Some(reason.clone()),
                ..plain(ExitCode::Failure, "push-failed", vec![line], None, again())
            }
        }
    }
}

fn diverged(remote_id: Option<&Oid>, missing_here: bool, remote: &str, refname: &str) -> PushAnswer {
    let others = Some(format!("whoever else pushed {refname} to {remote}"));
    let (line, owner, next) = match (remote_id, missing_here) {
        (None, _) => (
            format!("{SAVED}; {refname} was deleted from {remote} while this ran; nothing was pushed"),
            others,
            AGAIN.to_string(),
        ),
        (Some(id), false) => (
            format!(
                "{SAVED}; {remote} holds {refname} at {id}, which is not this request's last checkpoint and is not in \
                 this branch; nothing was pushed"
            ),
            others,
            format!("ask whoever pushed {refname} to {remote}, then {AGAIN}"),
        ),
        (Some(id), true) => (
            format!(
                "{SAVED}; {remote} holds {refname} at {id}, this request's last checkpoint, but that commit is no \
                 longer in this repository, so it cannot be kept; nothing was pushed"
            ),
            Some("this request".to_string()),
            format!("ask the zone coordinator; nothing on {remote} was changed"),
        ),
    };
    PushAnswer {
        remote_commit: remote_id.cloned(),
        ..plain(ExitCode::Refused, "remote-diverged", vec![line], owner, Some(next))
    }
}

fn plain(exit: ExitCode, outcome: &str, lines: Vec<String>, owner: Option<String>, next: Option<String>) -> PushAnswer {
    PushAnswer { exit, outcome: outcome.to_string(), lines, owner, next, remote_commit: None, kept: None, reason: None }
}
