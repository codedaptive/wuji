use verbs::report::{ExitCode, Holder};
use wuji_types::{BranchPush, Oid};

use super::{PushAnswer, PushVerb};

struct Words {
    again: String,
    done: Option<String>,
    opening: &'static str,
    closing: &'static str,
}

pub fn push_answer_for(
    answer: &BranchPush,
    remote: &str,
    refname: &str,
    tip: &Oid,
    verb: PushVerb<'_>,
) -> PushAnswer {
    let Words { again, done, opening, closing } = words_for(verb);
    match answer {
        BranchPush::Pushed { id, kept } => {
            let kept_line = kept.iter().map(|kept| format!("kept {remote}'s earlier {refname} at {kept}"));
            let lines = kept_line.chain([format!("pushed {refname} to {remote}; {remote} holds {id}")]).collect();
            PushAnswer {
                remote_commit: Some(id.clone()),
                kept: kept.clone(),
                ..plain(ExitCode::Done, "pushed", lines, None, done)
            }
        }
        BranchPush::AlreadyThere { id } => {
            let line = format!("{refname} on {remote} is already at {id}");
            let there = plain(ExitCode::Done, "already-pushed", vec![line], None, done);
            PushAnswer { remote_commit: Some(id.clone()), ..there }
        }
        BranchPush::RemoteAhead { remote_id } => {
            let holds = format!("{remote} holds {refname} at {remote_id}");
            let line = format!("{opening}{holds}, which already contains {tip}; nothing was pushed");
            let (exit, outcome, next) = match verb {
                PushVerb::SavePush { .. } => (ExitCode::Failure, "push-failed", Some(again)),
                PushVerb::Push { .. } => (ExitCode::Done, "remote-ahead", done),
            };
            PushAnswer { remote_commit: Some(remote_id.clone()), ..plain(exit, outcome, vec![line], None, next) }
        }
        BranchPush::NotVerified { remote_id } => {
            let holds = remote_id.as_ref().map_or("nothing".to_string(), ToString::to_string);
            let line = format!("pushed {refname} to {remote}, but {remote} holds {holds}{closing}");
            PushAnswer {
                remote_commit: remote_id.clone(),
                ..plain(ExitCode::Failure, "check-mismatch", vec![line], None, Some(again))
            }
        }
        BranchPush::Diverged { remote_id, missing_here } => {
            diverged(remote_id.as_ref(), *missing_here, remote, refname, verb)
        }
        BranchPush::RemoteRefused { why } => PushAnswer {
            reason: Some(why.clone()),
            ..plain(
                ExitCode::Refused,
                "push-refused",
                vec![format!("{opening}{remote} refused {refname}: {why}")],
                Some(format!("whoever runs {remote}")),
                Some(format!("fix what {remote} refused, then {again}")),
            )
        },
        BranchPush::Unreachable { reason } => {
            let first = reason.lines().next().unwrap_or_default();
            let line = format!("{opening}{remote} could not be reached: {first}");
            let whole = reason.strip_suffix('\n').map_or(reason.as_str(), |rest| rest.trim_end_matches('\r'));
            PushAnswer {
                reason: Some(whole.to_string()),
                ..plain(ExitCode::Failure, "remote-unreachable", vec![line], None, Some(again))
            }
        }
        BranchPush::LocalHookRefused { output } => {
            let first =
                format!("{opening}this repository's pre-push hook refused the push to {remote}; nothing was pushed");
            let lines = [first].into_iter().chain(output.iter().map(|line| format!("output: {line}"))).collect();
            PushAnswer {
                reason: Some(output.join("\n")),
                ..plain(
                    ExitCode::Refused,
                    "push-refused",
                    lines,
                    Some("whoever maintains the pre-push hook".to_string()),
                    Some(format!("fix what it reports, then {again}")),
                )
            }
        }
        BranchPush::Failed { reason } => {
            let line = format!("{opening}pushing {refname} to {remote} failed: {reason}");
            PushAnswer {
                reason: Some(reason.clone()),
                ..plain(ExitCode::Failure, "push-failed", vec![line], None, Some(again))
            }
        }
    }
}

fn words_for(verb: PushVerb<'_>) -> Words {
    match verb {
        PushVerb::SavePush { .. } => Words {
            again: "ccwuji save-push".to_string(),
            done: None,
            opening: "the commit is saved here; ",
            closing: "; the commit is saved here",
        },
        PushVerb::Push { branch } => Words {
            again: format!("ccwuji push {branch}"),
            done: Some("nothing to do".to_string()),
            opening: "",
            closing: "",
        },
    }
}

fn diverged(id: Option<&Oid>, missing_here: bool, remote: &str, refname: &str, verb: PushVerb<'_>) -> PushAnswer {
    let Words { again, opening, .. } = words_for(verb);
    let others = format!("whoever else pushed {refname} to {remote}");
    let holds = id.map(|id| format!("{opening}{remote} holds {refname} at {id}"));
    let (line, owner, next) = match (holds, verb, missing_here) {
        (None, ..) => {
            (format!("{opening}{refname} was deleted from {remote} while this ran; nothing was pushed"), others, again)
        }
        (Some(holds), PushVerb::Push { branch }, _) => (
            format!("{holds}, which {branch} does not contain; nothing was pushed, and the remote keeps its commits"),
            others,
            "decide which line stands; Wuji pushes a branch only forward".to_string(),
        ),
        (Some(holds), PushVerb::SavePush { holder }, false) => (
            holds + ", which is not " + holder.owner()
                + "'s last checkpoint and is not in this branch; nothing was pushed",
            others,
            format!("ask whoever pushed {refname} to {remote}, then {again}"),
        ),
        (Some(holds), PushVerb::SavePush { holder }, true) => {
            let asked = if holder == Holder::Request { "the zone coordinator" } else { holder.overseer() };
            let line = holds + ", " + holder.owner() + "'s last checkpoint, but that commit is no longer in this "
                + "repository, so it cannot be kept; nothing was pushed";
            (line, holder.owner().to_string(), format!("ask {asked}; nothing on {remote} was changed"))
        }
    };
    let answer = plain(ExitCode::Refused, "remote-diverged", vec![line], Some(owner), Some(next));
    PushAnswer { remote_commit: id.cloned(), ..answer }
}

fn plain(exit: ExitCode, outcome: &str, lines: Vec<String>, owner: Option<String>, next: Option<String>) -> PushAnswer {
    PushAnswer { exit, outcome: outcome.to_string(), lines, owner, next, remote_commit: None, kept: None, reason: None }
}
