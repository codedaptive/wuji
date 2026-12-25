use crate::{HotfixRefusal, OpPhase, PublishError, PushRefusal};
use std::fmt;

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PublishError::Squash(e) => write!(f, "publish: {e}"),
            PublishError::Land(e) => write!(f, "publish: {e}"),
            PublishError::Git(e) => write!(f, "publish git: {e}"),
            PublishError::Oplog(e) => write!(f, "publish op log: {e}"),
            PublishError::State(e) => write!(f, "publish: {e}"),
            PublishError::PushRefused { refname, refusal } => write!(
                f,
                "the remote refused the push of {refname} ({}); the remote's {refname} is still where the landing \
                 started, so nothing was published",
                match refusal {
                    HotfixRefusal::Push(reason) => why(reason),
                    HotfixRefusal::Guard(text) => text.clone(),
                }
            ),
            PublishError::CheckedOut { branch, paths } => {
                for path in paths {
                    writeln!(
                        f,
                        "{branch} is checked out at {}, so moving it would leave that checkout's files behind the \
                         branch",
                        path.display()
                    )?;
                }
                write!(f, "nothing was pushed or moved")
            }
            PublishError::RemoteMissing { remote, refname } => write!(
                f,
                "remote {remote} has no {refname} to publish onto; nothing was published"
            ),
            PublishError::PushIntent { op_id, phase: OpPhase::Intent } => write!(
                f,
                "the push intent {op_id} for this move is still open: a publish was interrupted between its steps, \
                 so nothing was pushed or changed; next: ccwuji publish, which reads the remote and closes it"
            ),
            PublishError::PushIntent { op_id, .. } => write!(
                f,
                "the push intent {op_id} for this move was already done when publish opened it, so nothing was \
                 pushed; next: check the remote's origin branch, then ccwuji publish"
            ),
        }
    }
}

fn why(refusal: &PushRefusal) -> String {
    match refusal {
        PushRefusal::StaleLease => "stale lease".to_string(),
        PushRefusal::NonFastForward => "not a fast-forward".to_string(),
        PushRefusal::Hook => "a hook on the remote declined it".to_string(),
        PushRefusal::Other(summary) => summary.clone(),
    }
}
