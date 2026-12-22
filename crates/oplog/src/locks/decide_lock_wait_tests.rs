// codechi:test zut

use std::path::PathBuf;
use std::time::Duration;

use super::{decide_lock_wait, LockError, LockName, LockRecord, LockWait};

fn holder() -> LockRecord {
    LockRecord {
        start: None,
        pid: 42,
        host: "h".to_string(),
        key: "k".to_string(),
        since: 7,
    }
}

fn held() -> LockError {
    LockError::Held {
        path: PathBuf::from("/s/wuji/locks/x.lock"),
        holder: holder(),
        removed_guards: Vec::new(),
    }
}

fn takeover() -> LockError {
    LockError::TakeoverInProgress {
        path: PathBuf::from("/s/wuji/locks/x.lock.takeover"),
        holder: holder(),
        removed_guards: Vec::new(),
    }
}

fn contended() -> LockError {
    LockError::Contended {
        path: PathBuf::from("/s/wuji/locks/x.lock"),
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

fn bad_name() -> LockError {
    LockError::BadName("x/y".to_string())
}

fn malformed() -> LockError {
    LockError::Malformed {
        path: Some(PathBuf::from("/s/wuji/locks/x.lock")),
        reason: "no pid".to_string(),
        removed_guards: Vec::new(),
    }
}

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn busy_lock_is_retried_under_its_names_bound_and_everything_else_refused() {
    use LockName::{Folder, Folders, Join, Land, Oplog, Rename};
    use LockWait::{Refuse, Retry};
    let rows: Vec<(&str, LockName, LockError, Duration, Duration, LockWait)> = vec![
        ("folders held at 0 s, bound 120 s", Folders, held(), ms(0), ms(120_000), Retry),
        ("folders held at 119.999 s, bound 120 s", Folders, held(), ms(119_999), ms(120_000), Retry),
        ("folders held at 120 s, bound 120 s", Folders, held(), ms(120_000), ms(120_000), Refuse),
        ("folders takeover at 0 s, bound 120 s", Folders, takeover(), ms(0), ms(120_000), Retry),
        ("folders takeover at 119.999 s, bound 120 s", Folders, takeover(), ms(119_999), ms(120_000), Retry),
        ("folders takeover at 120 s, bound 120 s", Folders, takeover(), ms(120_000), ms(120_000), Refuse),
        ("folders contended at 0 s, bound 120 s", Folders, contended(), ms(0), ms(120_000), Retry),
        ("folders contended at 119.999 s, bound 120 s", Folders, contended(), ms(119_999), ms(120_000), Retry),
        ("folders contended at 120 s, bound 120 s", Folders, contended(), ms(120_000), ms(120_000), Refuse),
        ("folders held at 0 s, bound 0", Folders, held(), ms(0), ms(0), Refuse),
        ("folders held at 199 ms, bound 200 ms", Folders, held(), ms(199), ms(200), Retry),
        ("folders held at 200 ms, bound 200 ms", Folders, held(), ms(200), ms(200), Refuse),
        ("folders io at 0 s, bound 120 s", Folders, io(), ms(0), ms(120_000), Refuse),
        ("folders bad name at 0 s, bound 120 s", Folders, bad_name(), ms(0), ms(120_000), Refuse),
        ("folders malformed at 0 s, bound 120 s", Folders, malformed(), ms(0), ms(120_000), Refuse),
        ("folder held at 119.999 s, bound 120 s", Folder("wo-1".to_string()), held(), ms(119_999), ms(120_000), Retry),
        ("folder held at 120 s, bound 120 s", Folder("wo-1".to_string()), held(), ms(120_000), ms(120_000), Refuse),
        ("folder takeover at 0 s, bound 120 s", Folder("wo-1".to_string()), takeover(), ms(0), ms(120_000), Retry),
        ("folder contended at 0 s, bound 120 s", Folder("wo-1".to_string()), contended(), ms(0), ms(120_000), Retry),
        ("folder held at 0 s, bound 0", Folder("wo-1".to_string()), held(), ms(0), ms(0), Refuse),
        ("folder io at 0 s, bound 120 s", Folder("wo-1".to_string()), io(), ms(0), ms(120_000), Refuse),
        ("folder bad name at 0 s, bound 120 s", Folder("wo-1".to_string()), bad_name(), ms(0), ms(120_000), Refuse),
        ("join held at 0 s, bound 120 s", Join("z".to_string()), held(), ms(0), ms(120_000), Retry),
        ("join held at bound", Join("z".into()), held(), ms(600_000), ms(600_000), Refuse),
        ("join immediate", Join("z".into()), held(), ms(0), ms(0), Refuse),
        ("land held at 0 s, bound 120 s", Land, held(), ms(0), ms(120_000), Refuse),
        ("rename held at 0 s, bound 120 s", Rename, held(), ms(0), ms(120_000), Refuse),
        ("oplog held at 9.999 s, bound 0", Oplog, held(), ms(9_999), ms(0), Retry),
        ("oplog held at 10 s, bound 0", Oplog, held(), ms(10_000), ms(0), Refuse),
        ("oplog takeover at 9.999 s, bound 0", Oplog, takeover(), ms(9_999), ms(0), Retry),
        ("oplog takeover at 10 s, bound 0", Oplog, takeover(), ms(10_000), ms(0), Refuse),
        ("oplog contended at 9.999 s, bound 0", Oplog, contended(), ms(9_999), ms(0), Retry),
        ("oplog contended at 10 s, bound 0", Oplog, contended(), ms(10_000), ms(0), Refuse),
        ("oplog held at 9.999 s, bound 120 s", Oplog, held(), ms(9_999), ms(120_000), Retry),
        ("oplog held at 10 s, bound 120 s", Oplog, held(), ms(10_000), ms(120_000), Refuse),
        ("oplog takeover at 9.999 s, bound 120 s", Oplog, takeover(), ms(9_999), ms(120_000), Retry),
        ("oplog takeover at 10 s, bound 120 s", Oplog, takeover(), ms(10_000), ms(120_000), Refuse),
        ("oplog contended at 9.999 s, bound 120 s", Oplog, contended(), ms(9_999), ms(120_000), Retry),
        ("oplog contended at 10 s, bound 120 s", Oplog, contended(), ms(10_000), ms(120_000), Refuse),
        ("oplog io at 0 s", Oplog, io(), ms(0), ms(0), Refuse),
        ("oplog bad name at 0 s", Oplog, bad_name(), ms(0), ms(0), Refuse),
        ("oplog malformed at 0 s", Oplog, malformed(), ms(0), ms(0), Refuse),
    ];
    for (case, name, error, waited, wait, want) in rows {
        assert_eq!(decide_lock_wait(&name, &error, waited, wait), want, "{case}");
    }
}
