use crate::{LockError, LockRecord};

impl LockError {
    pub fn removed_guards(&self) -> &[LockRecord] {
        match self {
            LockError::Held { removed_guards, .. }
            | LockError::TakeoverInProgress { removed_guards, .. }
            | LockError::Contended { removed_guards, .. }
            | LockError::Malformed { removed_guards, .. }
            | LockError::Io { removed_guards, .. } => removed_guards,
            LockError::NotOurs { .. }
            | LockError::BadName(_)
            | LockError::BadRecord(_)
            | LockError::HostUnknown(_) => &[],
        }
    }
}
