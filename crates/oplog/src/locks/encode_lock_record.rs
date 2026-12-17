//! A lock record as lock file text: pid, host, key, since and the optional process start.

use super::{LockError, LockRecord};

/// The record's file text. Refuses a host or key that is empty or would break the line format.
pub(crate) fn encode_lock_record(r: &LockRecord) -> Result<String, LockError> {
    check_field("host", &r.host)?;
    check_field("key", &r.key)?;
    let mut text = format!(
        "pid={}\nhost={}\nkey={}\nsince={}\n",
        r.pid, r.host, r.key, r.since
    );
    if let Some(start) = r.start {
        text.push_str(&format!("start={start}\n"));
    }
    Ok(text)
}

fn check_field(name: &str, value: &str) -> Result<(), LockError> {
    if value.is_empty() {
        return Err(LockError::BadRecord(format!("{name} is empty")));
    }
    if value.contains(['\n', '\r']) {
        return Err(LockError::BadRecord(format!(
            "{name} {value:?} holds a line break"
        )));
    }
    Ok(())
}
