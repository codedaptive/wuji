use crate::landing::write_checked_out::write_checked_out;
use crate::PromoteError;
use std::fmt;

impl fmt::Display for PromoteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotProtected { branch } => write!(f, "promote: {branch} is not a protected branch"),
            Self::NoCommit { commit } => write!(f, "promote: {commit} does not name a commit"),
            Self::NotForward { found, to } => write!(f, "promote: {found} cannot fast-forward to {to}"),
            Self::RemoteDiverged { found, to } => write!(f, "promote: remote at {found} diverged from {to}"),
            Self::PushRefused { refname, refusal } => write!(f, "promote: push of {refname} refused: {refusal:?}"),
            Self::CheckedOut { branch, paths } => write_checked_out(f, branch, paths),
            Self::PushNotRecorded { op_id, pushed } => {
                write!(f, "promote: could not record push {op_id} (pushed: {pushed}); repeat ccwuji promote")
            }
            Self::OpFailed(record) => write!(f, "promote: operation {} did not apply", record.op_id),
            Self::Oplog(e) => write!(f, "promote op log: {e}"),
            Self::Git(e) => write!(f, "promote git: {e}"),
        }
    }
}
