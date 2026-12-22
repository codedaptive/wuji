use crate::{LockError, LockRecord};

impl LockError {
    pub fn with_removed_guards(self, removed_guards: Vec<LockRecord>) -> LockError {
        match self {
            LockError::Held { path, holder, .. } => LockError::Held {
                path,
                holder,
                removed_guards,
            },
            LockError::TakeoverInProgress { path, holder, .. } => LockError::TakeoverInProgress {
                path,
                holder,
                removed_guards,
            },
            LockError::Contended { path, .. } => LockError::Contended { path, removed_guards },
            LockError::Malformed { path, reason, .. } => LockError::Malformed {
                path,
                reason,
                removed_guards,
            },
            LockError::Io { path, source, .. } => LockError::Io {
                path,
                source,
                removed_guards,
            },
            other @ (LockError::NotOurs { .. }
            | LockError::BadName(_)
            | LockError::BadRecord(_)
            | LockError::HostUnknown(_)) => other,
        }
    }
}
