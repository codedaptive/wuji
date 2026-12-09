//! The `oplog` wait: a busy lock is retried under 10 s and refused from 10 s on; any other refusal at once.

use std::path::PathBuf;
use std::time::Duration;

use super::{decide_oplog_wait, LockError, LockRecord, OplogWait};

fn holder() -> LockRecord {
    LockRecord {
        pid: 42,
        host: "h".to_string(),
        key: "k".to_string(),
        since: 7,
    }
}

fn held() -> LockError {
    LockError::Held {
        path: PathBuf::from("/s/wuji/locks/oplog.lock"),
        holder: holder(),
        removed_guards: Vec::new(),
    }
}

fn takeover() -> LockError {
    LockError::TakeoverInProgress {
        path: PathBuf::from("/s/wuji/locks/oplog.lock.takeover"),
        holder: holder(),
        removed_guards: Vec::new(),
    }
}

fn contended() -> LockError {
    LockError::Contended {
        path: PathBuf::from("/s/wuji/locks/oplog.lock"),
        removed_guards: Vec::new(),
    }
}

fn io() -> LockError {
    LockError::Io {
        path: PathBuf::from("/s/wuji/locks"),
        source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
        removed_guards: Vec::new(),
    }
}

fn malformed() -> LockError {
    LockError::Malformed {
        path: Some(PathBuf::from("/s/wuji/locks/oplog.lock")),
        reason: "no pid".to_string(),
        removed_guards: Vec::new(),
    }
}

#[test]
fn busy_lock_is_retried_under_ten_seconds_and_everything_else_refused() {
    let rows: Vec<(&str, LockError, Duration, OplogWait)> = vec![
        ("held at 0 s", held(), Duration::from_secs(0), OplogWait::Retry),
        ("held at 9.999 s", held(), Duration::from_millis(9_999), OplogWait::Retry),
        ("held at 10 s", held(), Duration::from_secs(10), OplogWait::Refuse),
        ("held at 60 s", held(), Duration::from_secs(60), OplogWait::Refuse),
        ("takeover at 0 s", takeover(), Duration::from_secs(0), OplogWait::Retry),
        ("takeover at 9.999 s", takeover(), Duration::from_millis(9_999), OplogWait::Retry),
        ("takeover at 10 s", takeover(), Duration::from_secs(10), OplogWait::Refuse),
        ("takeover at 60 s", takeover(), Duration::from_secs(60), OplogWait::Refuse),
        ("contended at 0 s", contended(), Duration::from_secs(0), OplogWait::Retry),
        ("contended at 9.999 s", contended(), Duration::from_millis(9_999), OplogWait::Retry),
        ("contended at 10 s", contended(), Duration::from_secs(10), OplogWait::Refuse),
        ("contended at 60 s", contended(), Duration::from_secs(60), OplogWait::Refuse),
        ("io at 0 s", io(), Duration::from_secs(0), OplogWait::Refuse),
        ("bad name at 0 s", LockError::BadName("x/y".to_string()), Duration::from_secs(0), OplogWait::Refuse),
        ("malformed at 0 s", malformed(), Duration::from_secs(0), OplogWait::Refuse),
    ];
    for (case, error, waited, want) in rows {
        assert_eq!(decide_oplog_wait(&error, waited), want, "{case}");
    }
}
